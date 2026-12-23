//! What the phone reads (`state`) and the changes it can make (`op`). Everything goes
//! through the same `cc_core` functions the window uses, so the rules are identical.

use super::ToUi;
use anyhow::{anyhow, bail, Result};
use cc_core::model::{self, events, goals, habits, notes, projects, routine, tasks};
use cc_core::quick_add::{self, QuickAdd};
use cc_core::Db;
use chrono::{Duration, NaiveDate, NaiveTime};
use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};

const ZONES_KEY: &str = "tz.zones";

fn date(d: NaiveDate) -> String {
    d.to_string()
}

fn minutes(t: NaiveTime) -> i64 {
    use chrono::Timelike;
    (t.hour() * 60 + t.minute()) as i64
}

fn time(t: NaiveTime) -> String {
    t.format("%H:%M").to_string()
}

fn task_json(t: &tasks::Task) -> Value {
    let preview = (!t.reward.trim().is_empty() || t.remind_daily.is_some() || t.due_time.is_some())
        .then(|| cc_core::reminders::finish_line(&t.reward, t.due_time.is_some().then_some(60)));
    json!({
        "id": t.id,
        "title": t.title,
        "notes": t.notes,
        "project_id": t.project_id,
        "project_name": t.project_name,
        "project_color": t.project_color,
        "due": t.due_date.map(date),
        "due_time": t.due_time.map(time),
        "day": date(t.scheduled_for),
        "done": t.done,
        "carried": t.carried_count,
        "steps_total": t.steps_total,
        "steps_done": t.steps_done,
        "remind_daily": t.remind_daily.map(time),
        "reward": t.reward,
        "preview": preview,
    })
}

fn event_json(e: &events::Event, h12: bool) -> Value {
    // The editable fields exactly as the window's editor sees them; the phone changes one
    // and sends the whole thing back to `event.update`.
    let inp = events::input_of(e);
    json!({
        "input": {
            "title": inp.title,
            "date": date(inp.date),
            "start": inp.start.map(time),
            "end": inp.end.map(time),
            "end_date": inp.end_date.map(date),
            "location": inp.location,
            "notes": inp.notes,
        },
        "id": e.id,
        "title": e.title,
        "start": e.starts_at.format("%Y-%m-%dT%H:%M").to_string(),
        "end": e.ends_at.map(|x| x.format("%Y-%m-%dT%H:%M").to_string()),
        "date": date(e.start_date()),
        "end_date": date(e.end_date()),
        "all_day": e.all_day,
        "location": e.location,
        "notes": e.notes,
        "source": e.source,
        "manual": e.is_manual(),
        "color": e.color,
        "done": e.done,
        "label": e.time_label(h12),
        "unix": cc_core::tz::unix(e.starts_at),
    })
}

fn block_json(b: &routine::Block, h12: bool) -> Value {
    json!({
        "id": b.id,
        "group": b.group,
        "weekday": b.weekday,
        "start_min": b.start,
        "end_min": b.end,
        "start": time(routine::min_time(b.start)),
        "end": time(routine::min_time(b.end)),
        "title": b.title,
        "detail": b.detail,
        "color": b.color,
        "label": b.time_label(h12),
    })
}

fn habit_json(h: &habits::Habit, today: NaiveDate) -> Value {
    let s = h.stats(today);
    let since = today - Duration::days(7 * 27);
    json!({
        "id": h.id,
        "name": h.name,
        "cadence": h.cadence,
        "target": h.target,
        "color": h.color,
        "archived": h.archived,
        "checks": h.checks.range(since..).map(|d| date(*d)).collect::<Vec<_>>(),
        "current": s.current,
        "best": s.best,
        "this_period": s.this_period,
        "rate": s.rate,
    })
}

fn goal_json(g: &goals::Goal, today: NaiveDate) -> Value {
    let pace = match g.pace(today) {
        goals::Pace::Done => "Done",
        goals::Pace::Overdue => "Overdue",
        goals::Pace::Ahead => "Ahead",
        goals::Pace::OnTrack => "On track",
        goals::Pace::Behind => "Behind",
        goals::Pace::Open => "",
    };
    json!({
        "id": g.id,
        "title": g.title,
        "unit": g.unit,
        "start": g.start,
        "current": g.current,
        "target": g.target,
        "current_fmt": goals::fmt_num(g.current),
        "target_fmt": goals::fmt_num(g.target),
        "deadline": g.deadline.map(date),
        "project_id": g.project_id,
        "project_name": g.project_name,
        "percent": g.percent(),
        "pace": pace,
        "days_left": g.days_left(today),
        "per_week": g.needed_per_week(today).map(goals::fmt_num),
    })
}

fn project_json(p: &projects::Project) -> Value {
    json!({
        "id": p.id,
        "name": p.name,
        "status": p.status,
        "description": p.description,
        "next_action": p.next_action,
        "progress": p.progress,
        "from_tasks": p.from_tasks,
        "color": p.color,
        "tasks_open": p.tasks_open,
        "tasks_done": p.tasks_done,
        "notes": p.notes,
        "percent": p.percent(),
    })
}

fn note_json(n: &notes::Note) -> Value {
    json!({
        "id": n.id,
        "body": n.body,
        "title": n.title(),
        "snippet": n.snippet(140),
        "html": cc_core::markdown::to_html(&n.body),
        "pinned": n.pinned,
        "project_id": n.project_id,
        "project_name": n.project_name,
        "project_color": n.project_color,
        "updated": n.updated_at,
        "ago": crate::widgets::ago(&n.updated_at),
    })
}

fn last_carry() -> &'static Mutex<Option<NaiveDate>> {
    static L: OnceLock<Mutex<Option<NaiveDate>>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(None))
}

/// Everything the phone shows. Events and deadlines cover `from..=to` (default: the past
/// week through the next ten weeks).
pub fn state(db: &mut Db, from: Option<NaiveDate>, to: Option<NaiveDate>) -> Value {
    let today = cc_core::time::today();
    // Same carry-over the window does when the date changes, in case the PC was asleep.
    {
        let mut last = last_carry().lock().unwrap();
        if *last != Some(today) {
            if tasks::carry_over(db, today).unwrap_or(0) > 0 {
                super::bump();
                super::to_ui(ToUi::Refresh);
            }
            *last = Some(today);
        }
    }
    let h12 = db.setting("clock").as_deref() != Some("24");
    let theme = crate::theme::current(db);
    let from = from.unwrap_or(today - Duration::days(7));
    let to = to.unwrap_or(today + Duration::days(70));
    let s = model::summary(db, today);
    let zones: Value = db
        .setting(ZONES_KEY)
        .and_then(|z| serde_json::from_str(&z).ok())
        .unwrap_or_else(|| serde_json::to_value(cc_core::tz::default_zones()).unwrap_or_default());
    json!({
        "today": date(today),
        "now": chrono::Local::now().naive_local().format("%Y-%m-%dT%H:%M:%S").to_string(),
        "h12": h12,
        "theme": if theme.is_dark() { "dark" } else { "light" },
        "theme_vars": theme.vars(),
        "bg": theme.bg.clone(),
        "currency": db.setting("currency.symbol").unwrap_or_else(|| "$".into()),
        "range": [date(from), date(to)],
        "today_tasks": tasks::for_day(db, today).iter().map(task_json).collect::<Vec<_>>(),
        "upcoming": tasks::upcoming(db, today).iter().map(task_json).collect::<Vec<_>>(),
        "events": events::between(db, from, to).iter().map(|e| event_json(e, h12)).collect::<Vec<_>>(),
        "deadlines": tasks::due_between(db, from, to).iter().map(task_json).collect::<Vec<_>>(),
        "routine": routine::list(db).iter().map(|b| block_json(b, h12)).collect::<Vec<_>>(),
        "habits": habits::list(db, true).iter().map(|h| habit_json(h, today)).collect::<Vec<_>>(),
        "goals": goals::list(db).iter().map(|g| goal_json(g, today)).collect::<Vec<_>>(),
        "projects": projects::list(db).iter().map(project_json).collect::<Vec<_>>(),
        "project_options": model::project_options(db).into_iter().map(|(id, name, color)| json!({ "id": id, "name": name, "color": color })).collect::<Vec<_>>(),
        "notes": notes::list(db, "").iter().map(note_json).collect::<Vec<_>>(),
        "zones": zones,
        "colors": projects::COLORS,
        "spending": { "this_month": s.spent_this_month_cents, "last_month": s.spent_last_month_cents },
    })
}

// ---------------------------------------------------------------------------------------

pub struct Outcome {
    pub result: Value,
    pub changed: bool,
    /// Label for an Undo button ("Task deleted").
    pub undo: Option<String>,
}

enum Undo {
    Task(tasks::Task),
    Event(events::Event),
    Habit(habits::Habit),
    Goal(goals::Goal, String),
    Project(projects::Deleted),
    Note(notes::Note),
    Blocks(Vec<routine::Block>),
    Routine(Vec<routine::Block>),
}

fn undo_slot() -> &'static Mutex<Option<Undo>> {
    static U: OnceLock<Mutex<Option<Undo>>> = OnceLock::new();
    U.get_or_init(|| Mutex::new(None))
}

fn i(v: &Value, k: &str) -> Result<i64> {
    v[k].as_i64().ok_or_else(|| anyhow!("missing {k}"))
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

fn opt_date(v: &Value, k: &str) -> Result<Option<NaiveDate>> {
    match v[k].as_str().filter(|x| !x.is_empty()) {
        None => Ok(None),
        Some(x) => Ok(Some(x.parse().map_err(|_| anyhow!("bad date {x}"))?)),
    }
}

fn opt_time(v: &Value, k: &str) -> Result<Option<NaiveTime>> {
    match v[k].as_str().filter(|x| !x.is_empty()) {
        None => Ok(None),
        Some(x) => Ok(Some(NaiveTime::parse_from_str(x, "%H:%M").map_err(|_| anyhow!("bad time {x}"))?)),
    }
}

fn day(v: &Value, k: &str) -> Result<NaiveDate> {
    opt_date(v, k)?.ok_or_else(|| anyhow!("missing {k}"))
}

fn event_input(v: &Value) -> Result<events::EventInput> {
    Ok(events::EventInput {
        title: s(v, "title").to_string(),
        date: day(v, "date")?,
        start: opt_time(v, "start")?,
        end: opt_time(v, "end")?,
        end_date: opt_date(v, "end_date")?,
        location: s(v, "location").to_string(),
        notes: s(v, "notes").to_string(),
    })
}

fn goal_input(v: &Value) -> Result<goals::GoalInput> {
    let num = |k: &str| v[k].as_f64().or_else(|| v[k].as_str().and_then(|x| x.replace(',', "").trim().parse().ok())).unwrap_or(0.0);
    Ok(goals::GoalInput {
        title: s(v, "title").to_string(),
        unit: s(v, "unit").to_string(),
        start: num("start"),
        current: num("current"),
        target: num("target"),
        deadline: opt_date(v, "deadline")?,
        project_id: v["project_id"].as_i64(),
    })
}

/// Hint under the add field, same wording as the window's ("Fri · due tomorrow 5 PM").
fn task_hint(db: &Db, text: &str, today: NaiveDate, h12: bool) -> String {
    let Some(QuickAdd::Task(t)) = quick_add::parse(text, today) else { return String::new() };
    let label = |d| crate::widgets::tasks::list::day_label(d, today);
    let mut parts = Vec::new();
    if t.scheduled_for != today {
        parts.push(label(t.scheduled_for));
    }
    if let Some(d) = t.due {
        let at = t.due_time.map(|x| format!(" {}", events::fmt_time(x, h12))).unwrap_or_default();
        parts.push(format!("due {}{at}", label(d).to_lowercase()));
    }
    if t.steps > 1 {
        parts.push(format!("{} steps", t.steps));
    }
    if let Some(q) = &t.project_query {
        parts.push(model::find_project(db, q).map(|p| p.1).unwrap_or_else(|| format!("no project “{q}”")));
    }
    parts.join(" · ")
}

fn read(result: Value) -> Result<Outcome> {
    Ok(Outcome { result, changed: false, undo: None })
}

fn wrote(result: Value) -> Result<Outcome> {
    Ok(Outcome { result, changed: true, undo: None })
}

fn deleted(what: Undo, label: &str) -> Result<Outcome> {
    *undo_slot().lock().unwrap() = Some(what);
    Ok(Outcome { result: Value::Null, changed: true, undo: Some(label.into()) })
}

fn ui(msg: ToUi) -> Result<Outcome> {
    super::to_ui(msg);
    read(Value::Null)
}

pub fn op(db: &mut Db, v: &Value) -> Result<Outcome> {
    let today = cc_core::time::today();
    let h12 = db.setting("clock").as_deref() != Some("24");
    let name = s(v, "op");
    match name {
        // --- quick add / tasks --------------------------------------------------------
        "task.hint" => read(json!(task_hint(db, s(v, "text"), today, h12))),
        "quick.add" => {
            let Some(entry) = quick_add::parse(s(v, "text"), today) else { bail!("nothing to add") };
            let created = model::apply_quick_add(db, &entry)?;
            let what = match created {
                model::Created::Task { .. } => "task",
                model::Created::Note { .. } => "note",
                model::Created::Event { .. } => "event",
            };
            wrote(json!(what))
        }
        "task.add" => {
            // Everything typed in a task field is a task, even if it starts with "n ".
            let raw = s(v, "text").to_string();
            let draft = match quick_add::parse(&raw, today) {
                Some(QuickAdd::Task(t)) => Some(t),
                Some(_) => match quick_add::parse(&format!("_ {raw}"), today) {
                    Some(QuickAdd::Task(mut t)) => {
                        t.title = t.title[2..].to_string();
                        Some(t)
                    }
                    _ => None,
                },
                None => None,
            };
            let Some(t) = draft else { bail!("nothing to add") };
            let project = t.project_query.as_deref().and_then(|q| model::find_project(db, q)).map(|p| p.0).or(v["project_id"].as_i64());
            let id = tasks::add_steps(db, &t.title, t.scheduled_for, t.due, project, t.steps)?;
            if t.due_time.is_some() {
                tasks::set_due_time(db, id, t.due_time)?;
            }
            let where_ = (t.scheduled_for != today).then(|| crate::widgets::tasks::list::day_label(t.scheduled_for, today));
            wrote(json!({ "id": id, "added_to": where_ }))
        }
        "task.done" => {
            let id = i(v, "id")?;
            tasks::set_done(db, id, v["done"].as_bool().unwrap_or(true))?;
            wrote(Value::Null)
        }
        "task.step" => {
            tasks::step(db, i(v, "id")?, v["delta"].as_i64().unwrap_or(1))?;
            wrote(Value::Null)
        }
        "task.set" => {
            let id = i(v, "id")?;
            match s(v, "field") {
                "title" => tasks::set_title(db, id, s(v, "value"))?,
                "notes" => tasks::set_notes(db, id, s(v, "value"))?,
                "due" => tasks::set_due(db, id, opt_date(v, "value")?)?,
                "due_time" => tasks::set_due_time(db, id, opt_time(v, "value")?)?,
                "remind_daily" => tasks::set_remind_daily(db, id, opt_time(v, "value")?)?,
                "reward" => tasks::set_reward(db, id, s(v, "value"))?,
                "project" => tasks::set_project(db, id, v["value"].as_i64())?,
                "steps" => tasks::set_steps(db, id, v["value"].as_i64().unwrap_or(1).clamp(1, 99))?,
                "day" => tasks::reschedule(db, id, day(v, "value")?)?,
                f => bail!("unknown task field {f}"),
            }
            wrote(tasks::get(db, id).map(|t| task_json(&t)).unwrap_or_default())
        }
        "task.move" => {
            // One place up (-1) or down (+1) within its day's open tasks.
            let id = i(v, "id")?;
            let t = tasks::get(db, id).ok_or_else(|| anyhow!("task not found"))?;
            let order: Vec<i64> = tasks::for_day(db, t.scheduled_for).iter().filter(|x| !x.done).map(|x| x.id).collect();
            let Some(pos) = order.iter().position(|x| *x == id) else { return read(Value::Null) };
            let to = (pos as i64 + v["delta"].as_i64().unwrap_or(1)).clamp(0, order.len() as i64 - 1) as usize;
            tasks::reorder(db, &tasks::moved(&order, id, to))?;
            wrote(Value::Null)
        }
        "task.delete" => {
            let Some(t) = tasks::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Task(t), "Task deleted")
        }
        "project.tasks" => read(json!(tasks::for_project(db, i(v, "id")?).iter().map(task_json).collect::<Vec<_>>())),

        // --- events -------------------------------------------------------------------
        "event.add" => wrote(json!(events::add(db, &event_input(v)?)?)),
        "event.update" => {
            events::update(db, i(v, "id")?, &event_input(v)?)?;
            wrote(Value::Null)
        }
        "event.color" => {
            events::set_color(db, i(v, "id")?, v["color"].as_str())?;
            wrote(Value::Null)
        }
        "event.done" => {
            let id = i(v, "id")?;
            if v["done"].as_bool().unwrap_or(true) {
                events::mark_done(db, id, today)?;
            } else {
                events::mark_undone(db, id)?;
            }
            wrote(Value::Null)
        }
        "event.delete" => {
            let Some(e) = events::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Event(e), "Event deleted")
        }
        "zones.set" => {
            let zones: Vec<cc_core::tz::Zone> = serde_json::from_value(v["zones"].clone())?;
            for z in &zones {
                if cc_core::tz::parse(&z.tz).is_none() {
                    bail!("unknown time zone {}", z.tz);
                }
            }
            db.set_setting(ZONES_KEY, &serde_json::to_string(&zones)?)?;
            wrote(Value::Null)
        }

        // --- weekly routine -------------------------------------------------------------
        "routine.add" => {
            let mins = |k: &str| -> Result<i64> { opt_time(v, k)?.map(minutes).ok_or_else(|| anyhow!("Pick a start and end time")) };
            let (start, end) = (mins("start")?, mins("end")?);
            let id = routine::add(db, i(v, "weekday")?, start, if end == 0 { routine::DAY_MIN } else { end }, s(v, "title"))?;
            routine::set_detail(db, id, s(v, "detail"))?;
            wrote(json!(id))
        }
        "routine.set" => {
            let id = i(v, "id")?;
            let all = v["all"].as_bool().unwrap_or(false);
            let at = |v: &Value| -> Result<i64> { opt_time(v, "value")?.map(minutes).ok_or_else(|| anyhow!("Pick a time")) };
            match s(v, "field") {
                "title" => drop(routine::set_title(db, id, s(v, "value"), all)?),
                "detail" => routine::set_detail(db, id, s(v, "value"))?,
                "start" => drop(routine::set_start(db, id, at(v)?, all)?),
                "end" => drop(routine::set_end(db, id, at(v)?, all)?),
                "color" => drop(routine::set_color(db, id, v["value"].as_str(), all)?),
                f => bail!("unknown block field {f}"),
            }
            wrote(Value::Null)
        }
        "routine.day" => {
            let gone = routine::set_day(db, i(v, "id")?, i(v, "weekday")?, v["on"].as_bool().unwrap_or(true))?;
            if gone.is_empty() { wrote(Value::Null) } else { deleted(Undo::Blocks(gone), "Taken off that day") }
        }
        "routine.delete" => {
            let gone = routine::delete(db, i(v, "id")?, v["all"].as_bool().unwrap_or(false))?;
            if gone.is_empty() {
                return read(Value::Null);
            }
            deleted(Undo::Blocks(gone), "Block deleted")
        }
        "routine.reset" => {
            let old = routine::reset(db)?;
            deleted(Undo::Routine(old), "Back to the base week")
        }

        // --- habits & goals -----------------------------------------------------------
        "habit.toggle" => wrote(json!(habits::toggle(db, i(v, "id")?, opt_date(v, "day")?.unwrap_or(today))?)),
        "habit.add" => wrote(json!(habits::add(db, s(v, "name"), s(v, "cadence"), v["target"].as_i64().unwrap_or(1), s(v, "color"))?)),
        "habit.update" => {
            habits::update(db, i(v, "id")?, s(v, "name"), s(v, "cadence"), v["target"].as_i64().unwrap_or(1), s(v, "color"))?;
            wrote(Value::Null)
        }
        "habit.archive" => {
            habits::set_archived(db, i(v, "id")?, v["archived"].as_bool().unwrap_or(true))?;
            wrote(Value::Null)
        }
        "habit.delete" => {
            let Some(h) = habits::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Habit(h), "Habit deleted")
        }
        "goal.add" => wrote(json!(goals::add(db, &goal_input(v)?)?)),
        "goal.update" => {
            goals::update(db, i(v, "id")?, &goal_input(v)?)?;
            wrote(Value::Null)
        }
        "goal.current" => {
            let value = v["value"].as_f64().or_else(|| v["value"].as_str().and_then(|x| x.replace(',', "").trim().parse().ok()));
            goals::set_current(db, i(v, "id")?, value.ok_or_else(|| anyhow!("not a number"))?)?;
            wrote(Value::Null)
        }
        "goal.delete" => {
            let Some((g, created)) = goals::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Goal(g, created), "Goal deleted")
        }

        // --- projects -----------------------------------------------------------------
        "project.add" => wrote(json!(projects::add(db, s(v, "name"), s(v, "status").trim().is_empty().then_some("active").unwrap_or(s(v, "status")))?)),
        "project.set" => {
            let id = i(v, "id")?;
            match s(v, "field") {
                "name" => projects::set_name(db, id, s(v, "value"))?,
                "description" => projects::set_description(db, id, s(v, "value"))?,
                "next_action" => projects::set_next_action(db, id, s(v, "value"))?,
                "progress" => projects::set_progress(db, id, v["value"].as_i64().unwrap_or(0).clamp(0, 100))?,
                "from_tasks" => projects::set_from_tasks(db, id, v["value"].as_bool().unwrap_or(false))?,
                "color" => projects::set_color(db, id, s(v, "value"))?,
                "status" => projects::set_status(db, id, s(v, "value"))?,
                f => bail!("unknown project field {f}"),
            }
            wrote(Value::Null)
        }
        "project.delete" => {
            let Some(d) = projects::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Project(d), "Project deleted")
        }

        // --- notes --------------------------------------------------------------------
        "note.add" => wrote(json!(notes::add(db, s(v, "body"), v["project_id"].as_i64())?)),
        "note.body" => {
            let id = i(v, "id")?;
            notes::set_body(db, id, s(v, "body"))?;
            wrote(notes::get(db, id).map(|n| note_json(&n)).unwrap_or_default())
        }
        "note.pin" => {
            notes::set_pinned(db, i(v, "id")?, v["pinned"].as_bool().unwrap_or(true))?;
            wrote(Value::Null)
        }
        "note.project" => {
            notes::set_project(db, i(v, "id")?, v["project_id"].as_i64())?;
            wrote(Value::Null)
        }
        "note.check" => {
            let id = i(v, "id")?;
            notes::toggle_checkbox(db, id, i(v, "index")? as usize)?;
            wrote(notes::get(db, id).map(|n| note_json(&n)).unwrap_or_default())
        }
        "note.delete_if_empty" => {
            let gone = notes::delete_if_empty(db, i(v, "id")?)?;
            Ok(Outcome { result: json!(gone), changed: gone, undo: None })
        }
        "note.delete" => {
            let Some(n) = notes::delete(db, i(v, "id")?)? else { return read(Value::Null) };
            deleted(Undo::Note(n), "Note deleted")
        }

        // --- undo ---------------------------------------------------------------------
        "undo" => {
            let Some(u) = undo_slot().lock().unwrap().take() else { bail!("nothing to undo") };
            match u {
                Undo::Task(t) => tasks::restore(db, &t)?,
                Undo::Event(e) => events::restore(db, &e)?,
                Undo::Habit(h) => habits::restore(db, &h)?,
                Undo::Goal(g, c) => goals::restore(db, &g, &c)?,
                Undo::Project(d) => projects::restore(db, &d)?,
                Undo::Note(n) => notes::restore(db, &n)?,
                Undo::Blocks(b) => routine::restore(db, &b)?,
                Undo::Routine(b) => routine::replace_all(db, &b)?,
            }
            wrote(Value::Null)
        }

        // --- assistant (runs in the window) ---------------------------------------------
        "ai.send" => ui(ToUi::AiSend(s(v, "text").to_string())),
        "ai.decide" => ui(ToUi::AiDecide {
            item: i(v, "item")? as usize,
            idx: v["idx"].as_i64().map(|x| x as usize),
            apply: v["apply"].as_bool().unwrap_or(false),
        }),
        "ai.stop" => ui(ToUi::AiStop),
        "ai.retry" => ui(ToUi::AiRetry),
        "ai.new" => ui(ToUi::AiNew),

        other => bail!("unknown operation {other}"),
    }
}
