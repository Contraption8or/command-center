//! Progress: how this week is going. Tasks finished each day, habits kept, how far along each
//! project is, and whether goals are on pace.

use super::habits::goals::{pace_color, pace_label};
use super::{ProgressBar, WidgetDef};
use crate::icons;
use crate::state::{use_ui, Action, Command, View};
use crate::store::use_store;
use cc_core::model::goals::{self, fmt_num};
use cc_core::model::habits::{self, week_start};
use cc_core::model::{progress, projects, tasks};
use chrono::Duration;
use dioxus::prelude::*;

pub static DEF: WidgetDef = WidgetDef {
    id: "progress",
    title: "Progress",
    icon: icons::PROGRESS,
    full,
    commands,
    search: None,
    open_item: None,
    on_message: None,
};

/// Days in the chart.
const DAYS: i64 = 14;

fn commands() -> Vec<Command> {
    vec![Command::new("Go to", icons::PROGRESS, "Progress", Action::Open(View::Widget("progress"))).keywords("stats track week review done")]
}

fn full() -> Element {
    let store = use_store();
    let ui = use_ui();
    let today = *ui.today.read();
    let mon = week_start(today);
    let (days, last_week, today_list, hs, ps, by_project, gs) = store.read(|db| {
        (
            progress::done_by_day(db, today - Duration::days(DAYS - 1), today),
            // Up to the same weekday, so a week in progress compares fairly.
            progress::done_by_day(db, mon - Duration::days(7), today - Duration::days(7)).iter().map(|d| d.1).sum::<i64>(),
            tasks::for_day(db, today),
            habits::list(db, false),
            projects::list(db),
            progress::done_by_project(db, mon),
            goals::list(db),
        )
    });
    let this_week: i64 = days.iter().filter(|d| d.0 >= mon).map(|d| d.1).sum();
    let diff = this_week - last_week;
    let trend = match diff {
        0 => "same as last week".to_string(),
        d if d > 0 => format!("{d} more than last week"),
        d => format!("{} fewer than last week", -d),
    };
    let today_done = today_list.iter().filter(|t| t.done).count();

    // Habits: check-ins so far this week against what's due by today (weekly ones by Sunday).
    let elapsed = (today - mon).num_days() + 1;
    let habit_rows: Vec<_> = hs
        .into_iter()
        .map(|h| {
            let n = h.checks.range(mon..=today).count() as i64;
            let goal = if h.is_weekly() { h.target } else { 7 };
            let s = h.stats(today);
            (h, n, goal, s)
        })
        .collect();
    let kept: i64 = habit_rows.iter().map(|(h, n, _, _)| if h.is_weekly() { *n.min(&h.target) } else { *n }).sum();
    let due: i64 = habit_rows.iter().map(|(h, ..)| if h.is_weekly() { h.target } else { elapsed }).sum();
    let active: Vec<_> = ps.into_iter().filter(|p| matches!(p.status.as_str(), "active" | "planned" | "paused")).collect();
    let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
    let (open_goals, _): (Vec<_>, Vec<_>) = gs.into_iter().partition(|g| !g.is_done());

    rsx! {
        div { class: "pane progress",
            div { class: "kpis",
                div { class: "kpi", span { class: "kpi-l", "Done today" } span { class: "kpi-v", "{today_done}" small { "/{today_list.len()}" } } span { class: "kpi-n", "{today_list.len() - today_done} left" } }
                div { class: "kpi", span { class: "kpi-l", "Done this week" } span { class: "kpi-v", "{this_week}" } span { class: "kpi-n", "{trend}" } }
                div { class: "kpi", span { class: "kpi-l", "Habits kept" } span { class: "kpi-v", "{kept}" small { "/{due}" } } span { class: "kpi-n", if due == 0 { "No habits" } else { "{kept * 100 / due.max(1)}% this week" } } }
            }
            section { class: "group",
                div { class: "group-head", span { "Tasks done per day" } div { class: "grow" } span { class: "muted", "Last {DAYS} days" } }
                div { class: "chart", role: "img", "aria-label": "Tasks done per day over the last {DAYS} days",
                    for (d, n) in days {
                        div { key: "{d}", class: if d == today { "bar-col today" } else { "bar-col" }, tabindex: 0,
                            div { class: "bar-plot",
                                // The best day and today are labelled; the rest show on hover.
                                if n > 0 { span { class: if n == max || d == today { "bar-n on" } else { "bar-n" }, style: "bottom: calc({n * 100 / max}% * .82)", "{n}" } }
                                div { class: "bar-mark", style: "height: calc({n * 100 / max}% * .82)" }
                            }
                            span { class: "bar-x", "{&d.format(\"%a\").to_string()[..1]}" }
                            span { class: "bar-tip", "{d.format(\"%a, %b %-d\")}: {n} done" }
                        }
                    }
                }
            }
            section { class: "group",
                div { class: "group-head", span { "Projects" } div { class: "grow" } span { class: "muted", "Done this week" } }
                if active.is_empty() { div { class: "empty-line", "No open projects" } }
                for p in active {
                    button { key: "{p.id}", class: "track",
                        onclick: move |_| { *super::projects::SELECTED.write() = Some(p.id); ui.open(View::Widget("projects")); },
                        div { class: "track-top",
                            i { class: "dot", style: "background: {p.color}" }
                            span { class: "ell", "{p.name}" }
                            div { class: "grow" }
                            b { class: "num", "{p.percent()}%" }
                            span { class: "track-n num", "{by_project.get(&p.id).copied().unwrap_or(0)}" }
                        }
                        ProgressBar { pct: p.percent(), color: p.color.clone() }
                    }
                }
            }
            section { class: "group",
                div { class: "group-head", span { "Habits" } div { class: "grow" } span { class: "muted", "This week" } }
                if habit_rows.is_empty() { div { class: "empty-line", "No habits" } }
                for (h, n, goal, s) in habit_rows {
                    div { key: "{h.id}", class: "track",
                        div { class: "track-top",
                            i { class: "dot", style: "background: {h.color}" }
                            span { class: "ell", "{h.name}" }
                            div { class: "grow" }
                            if s.current > 0 { span { class: "muted num", "{super::habits::streak_text(&h, s.current)} streak" } }
                            span { class: "track-n num", b { "{n}" } "/{goal}" }
                        }
                        ProgressBar { pct: n * 100 / goal.max(1), color: h.color.clone() }
                    }
                }
            }
            if !open_goals.is_empty() {
                section { class: "group",
                    div { class: "group-head", span { "Goals" } }
                    for g in open_goals {
                        {
                            let pace = g.pace(today);
                            let unit = if g.unit.is_empty() { String::new() } else { format!(" {}", g.unit) };
                            rsx! {
                                div { key: "{g.id}", class: "track",
                                    div { class: "track-top",
                                        span { class: "ell", "{g.title}" }
                                        span { class: "pill {pace_label(pace).1}", "{pace_label(pace).0}" }
                                        div { class: "grow" }
                                        span { class: "muted num", "{fmt_num(g.current)} of {fmt_num(g.target)}{unit}" }
                                        b { class: "track-n num", "{g.percent()}%" }
                                    }
                                    ProgressBar { pct: g.percent(), color: pace_color(pace) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
