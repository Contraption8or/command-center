//! Planner: the week as seven columns plus "Later", with each day's events above its tasks.
//! Type in a column to add to that day; drag tasks between days or up and down within one.

use super::tasks::list::{create_task, TaskDetail, DRAGGING, OVER_DAY};
use super::tasks::{day_label, AddTask};
use super::{ProgressBar, WidgetDef};
use crate::icons::{self, Icon};
use crate::state::{use_ui, Action, Command, View};
use crate::store::use_store;
use cc_core::model::events::{self, Event};
use cc_core::model::habits::week_start;
use cc_core::model::tasks::{self, Task, LATER};
use chrono::{Datelike, Duration, NaiveDate};
use dioxus::prelude::*;

pub static DEF: WidgetDef = WidgetDef {
    id: "planner",
    title: "Planner",
    icon: icons::PLANNER,
    full,
    commands,
    search: None,
    open_item: None,
    on_message: None,
};

/// Weeks away from the current one.
static WEEK: GlobalSignal<i64> = Signal::global(|| 0);
/// Task open in the editor.
static OPEN: GlobalSignal<Option<i64>> = Signal::global(|| None);
/// Row a dragged task would land above.
static OVER: GlobalSignal<Option<i64>> = Signal::global(|| None);

fn commands() -> Vec<Command> {
    vec![Command::new("Go to", icons::PLANNER, "Planner", Action::Open(View::Widget("planner"))).keywords("week todo plan board tasks")]
}

fn full() -> Element {
    let store = use_store();
    let ui = use_ui();
    let today = *ui.today.read();
    let mon = week_start(today) + Duration::days(7 * WEEK());
    let sun = mon + Duration::days(6);
    let (week, later, evs) = store.read(|db| (tasks::between(db, mon, sun), tasks::between(db, LATER, LATER), events::between(db, mon, sun)));
    let later: Vec<Task> = later.into_iter().filter(|t| !t.done).collect();
    let done = week.iter().filter(|t| t.done).count();
    let total = week.len();
    let pct = if total == 0 { 0 } else { (done * 100 / total) as i64 };
    let title = if mon.month() == sun.month() {
        format!("{} – {}", mon.format("%b %-d"), sun.format("%-d"))
    } else {
        format!("{} – {}", mon.format("%b %-d"), sun.format("%b %-d"))
    };
    let editing = OPEN().and_then(|id| store.read(|db| tasks::get(db, id)));
    let s_del = store.clone();

    rsx! {
        div { class: "planner",
            div { class: "toolbar",
                button { class: "icon-btn", title: "Previous week", onclick: move |_| *WEEK.write() -= 1, Icon { d: icons::ARROW_LEFT } }
                button { class: "btn", disabled: WEEK() == 0, onclick: move |_| *WEEK.write() = 0, "This week" }
                button { class: "icon-btn", title: "Next week", onclick: move |_| *WEEK.write() += 1, Icon { d: icons::ARROW_RIGHT } }
                span { class: "toolbar-title", "{title}" }
                div { class: "grow" }
                div { class: "week-meter",
                    span { class: "num", b { "{done}" } " of {total} done" }
                    ProgressBar { pct, color: "var(--good)" }
                    b { class: "num", "{pct}%" }
                }
            }
            div { class: "planner-form", AddTask { compact: false } }
            div { class: "plan-cols",
                for i in 0..7i64 {
                    {
                        let day = mon + Duration::days(i);
                        rsx! {
                            Column {
                                key: "{day}",
                                day,
                                tasks: week.iter().filter(|t| t.scheduled_for == day).cloned().collect::<Vec<_>>(),
                                events: evs.iter().filter(|e| !e.days_in(day, day).is_empty()).cloned().collect::<Vec<_>>(),
                            }
                        }
                    }
                }
                Column { key: "later", day: LATER, tasks: later, events: Vec::new() }
            }
            if let Some(t) = editing {
                div { class: "plan-editor",
                    div { class: "group-head",
                        span { "Task" }
                        div { class: "grow" }
                        button { class: "icon-btn", title: "Close", onclick: move |_| *OPEN.write() = None, Icon { d: icons::CLOSE } }
                    }
                    TaskDetail { key: "{t.id}", task: t.clone(),
                        on_delete: move |_| {
                            *OPEN.write() = None;
                            if let Ok(Some(t)) = s_del.write(|db| tasks::delete(db, t.id)) {
                                ui.notify_undo(format!("Deleted “{}”", t.title), move |s| { let _ = s.write(|db| tasks::restore(db, &t)); });
                            }
                        } }
                }
            }
        }
    }
}

#[component]
fn Column(day: NaiveDate, tasks: Vec<Task>, events: Vec<Event>) -> Element {
    let store = use_store();
    let ui = use_ui();
    let today = *ui.today.read();
    let h12 = *ui.h12.read();
    let mut text = use_signal(String::new);
    let done = tasks.iter().filter(|t| t.done).count();
    let total = tasks.len();
    let pct = (done * 100).checked_div(total).unwrap_or(0);
    let order: Vec<i64> = tasks.iter().filter(|t| !t.done).map(|t| t.id).collect();
    let over = OVER_DAY() == Some(day);
    let class = format!(
        "plan-col{}{}{}{}",
        if day == today { " today" } else { "" },
        if day < today { " past" } else { "" },
        if day == LATER { " later" } else { "" },
        if over { " over" } else { "" }
    );
    let s_add = store.clone();
    rsx! {
        section { class: "{class}",
            ondragover: move |e| {
                e.prevent_default();
                if DRAGGING().is_some() && OVER_DAY() != Some(day) {
                    *OVER_DAY.write() = Some(day);
                }
            },
            ondrop: move |e| {
                e.prevent_default();
                let (dragged, above) = (DRAGGING(), OVER());
                *DRAGGING.write() = None;
                *OVER_DAY.write() = None;
                *OVER.write() = None;
                let Some(id) = dragged else { return };
                let at = above.and_then(|a| order.iter().position(|&x| x == a));
                // `moved` counts places without the dragged task.
                let from = order.iter().position(|&x| x == id);
                let to = match (at, from) { (Some(a), Some(f)) if f < a => a - 1, (Some(a), _) => a, (None, _) => order.len() };
                let new = tasks::moved(&order, id, to);
                let _ = store.write(|db| {
                    if from.is_none() {
                        tasks::reschedule(db, id, day)?;
                    }
                    if new != order { tasks::reorder(db, &new) } else { Ok(()) }
                });
            },
            header { class: "plan-head",
                if day == LATER {
                    span { class: "plan-day", "Later" }
                } else {
                    span { class: "plan-day", "{day.format(\"%a\")}" }
                    span { class: "plan-date", "{day.day()}" }
                }
                div { class: "grow" }
                if total > 0 { span { class: "num muted", if day == LATER { "{total}" } else { "{done}/{total}" } } }
            }
            if day != LATER {
                div { class: "plan-bar", div { style: "width: {pct}%" } }
            }
            div { class: "plan-list",
                for e in events {
                    button { key: "e{e.id}", class: if e.done { "plan-ev done" } else { "plan-ev" }, title: "{e.title} · {e.time_label(h12)}",
                        style: "{super::events::color_style(e.color.as_deref())}",
                        onclick: move |_| { *super::events::SELECTED.write() = Some(e.id); ui.open(View::Widget("events")); },
                        if !e.all_day { span { class: "num", "{events::fmt_time(e.starts_at.time(), h12)}" } }
                        span { class: "ell", "{e.title}" }
                    }
                }
                for t in tasks { PlanTask { key: "{t.id}", task: t } }
            }
            input { class: "plan-add", placeholder: "Add a task", spellcheck: "false", value: "{text}", "aria-label": "Add a task to {day_label(day, today)}",
                oninput: move |e| text.set(e.value()),
                onkeydown: move |e| if e.key() == Key::Enter && create_task(&s_add, ui, &text.peek().clone(), day, None) { text.set(String::new()); },
            }
        }
    }
}

#[component]
fn PlanTask(task: Task) -> Element {
    let store = use_store();
    let ui = use_ui();
    let today = *ui.today.read();
    let h12 = *ui.h12.read();
    let id = task.id;
    let done = task.done;
    let steps = task.has_steps();
    let (s_check, s_back) = (store.clone(), store);
    let class = format!(
        "plan-task{}{}{}{}",
        if done { " done" } else { "" },
        if OPEN() == Some(id) { " sel" } else { "" },
        if DRAGGING() == Some(id) { " dragging" } else { "" },
        if OVER() == Some(id) && DRAGGING().is_some_and(|d| d != id) { " above" } else { "" }
    );
    let due = task.due_date.filter(|_| !done).map(|d| {
        let label = match task.due_time {
            Some(t) => format!("{} {}", day_label(d, today), events::fmt_time(t, h12)),
            None => day_label(d, today),
        };
        (if d < today { "late" } else if d == today { "soon" } else { "" }, label)
    });
    let has_meta = steps || due.is_some() || task.project_name.is_some() || (task.carried_count > 0 && !done);
    rsx! {
        div { class: "{class}", draggable: !done, "data-task-id": "{id}", style: task.project_color.as_ref().map(|c| format!("--pc: {c}")),
            ondragstart: move |_| *DRAGGING.write() = Some(id),
            ondragend: move |_| { *DRAGGING.write() = None; *OVER_DAY.write() = None; *OVER.write() = None; },
            ondragover: move |_| if !done && OVER() != Some(id) { *OVER.write() = Some(id); },
            ondragleave: move |_| if OVER() == Some(id) { *OVER.write() = None; },
            onclick: move |_| { let next = if OPEN() == Some(id) { None } else { Some(id) }; *OPEN.write() = next; },
            button { class: if done { "box on" } else { "box" }, title: if done { "Mark not done" } else if steps { "Check off a step (right-click to undo one)" } else { "Mark done" },
                onclick: move |e| { e.stop_propagation(); let _ = s_check.write(|db| if steps && !done { tasks::step(db, id, 1) } else { tasks::set_done(db, id, !done) }); },
                oncontextmenu: move |e| { e.prevent_default(); if steps { let _ = s_back.write(|db| tasks::step(db, id, -1)); } },
                Icon { d: icons::CHECK }
            }
            div { class: "plan-task-main",
                span { class: "plan-task-title", "{task.title}" }
                if has_meta {
                    div { class: "plan-meta",
                        if let Some(p) = &task.project_name { span { class: "plan-proj", i { class: "dot" } span { class: "ell", "{p}" } } }
                        if steps { span { class: "num", "{task.steps_done}/{task.steps_total}" } }
                        if let Some((cls, label)) = due { span { class: "{cls}", "Due {label}" } }
                        if task.carried_count > 0 && !done { span { class: if task.carried_count >= 3 { "soon" } else { "" }, title: "Days carried over", "{task.carried_count}d late" } }
                    }
                }
                if steps && !done { ProgressBar { pct: (task.fraction() * 100.0).round() as i64, color: "var(--good)" } }
            }
        }
    }
}
