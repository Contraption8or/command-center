//! Tasks: today's list as a small panel, and every open task grouped by day or project.

pub(crate) mod list;

pub use list::{day_label, AddTask, TaskList};

use super::{Hit, ProgressBar, WidgetDef};
use crate::icons::{self, Icon};
use crate::state::{use_ui, Action, Command, View};
use crate::store::use_store;
use cc_core::model::tasks::{self, Task};
use dioxus::prelude::*;


pub static DEF: WidgetDef = WidgetDef {
    id: "tasks",
    title: "Tasks",
    icon: icons::TASKS,
    full,
    commands,
    search: Some(search),
    open_item: Some(open_item),
    on_message: None,
};

/// Today's list with how far along it is, for a small panel.
pub fn today() -> Element {
    let store = use_store();
    let today = *use_ui().today.read();
    let list = store.read(|db| tasks::for_day(db, today));
    rsx! {
        div { class: "pane",
            DayMeter { tasks: list.clone() }
            AddTask { compact: true }
            if list.is_empty() { div { class: "empty-line", "Nothing planned" } }
            TaskList { tasks: list, compact: false, day: Some(today) }
        }
    }
}

/// "3 of 8 done" over a bar.
#[component]
pub fn DayMeter(tasks: Vec<Task>) -> Element {
    let done = tasks.iter().filter(|t| t.done).count();
    let total = tasks.len();
    let part: f64 = tasks.iter().map(Task::fraction).sum();
    let pct = if total == 0 { 0 } else { (part * 100.0 / total as f64).round() as i64 };
    rsx! {
        div { class: "meter",
            div { class: "meter-top",
                b { "{done}" }
                span { "of {total} done" }
                div { class: "grow" }
                b { "{pct}%" }
            }
            ProgressBar { pct, color: "var(--good)" }
        }
    }
}

/// How the full list is grouped.
const GROUP_KEY: &str = "tasks.group";

fn full() -> Element {
    let store = use_store();
    let today = *use_ui().today.read();
    let mut find = use_signal(String::new);
    let by_project = store.read(|db| db.setting(GROUP_KEY)).as_deref() == Some("project");
    let (today_list, upcoming) = store.read(|db| (tasks::for_day(db, today), tasks::upcoming(db, today)));
    let q = find.read().trim().to_lowercase();
    let hit = |t: &Task| q.is_empty() || t.title.to_lowercase().contains(&q) || t.project_name.as_deref().is_some_and(|p| p.to_lowercase().contains(&q));
    let all: Vec<Task> = today_list.into_iter().chain(upcoming).filter(hit).collect();
    let open = all.iter().filter(|t| !t.done).count();

    // (key, heading, side note, day the list stands for, tasks), in the order they first appear.
    type Group = (String, String, String, Option<chrono::NaiveDate>, Vec<Task>);
    let mut groups: Vec<Group> = Vec::new();
    for t in all {
        let key = if by_project { t.project_id.map_or("none".into(), |p| p.to_string()) } else { t.scheduled_for.to_string() };
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.4.push(t),
            None if by_project => groups.push((key, t.project_name.clone().unwrap_or_else(|| "No project".into()), String::new(), None, vec![t])),
            None => {
                let d = t.scheduled_for;
                let note = if d == tasks::LATER { String::new() } else { d.format("%b %-d").to_string() };
                groups.push((key, day_label(d, today), note, Some(d), vec![t]))
            }
        }
    }
    let (s_day, s_proj) = (store.clone(), store.clone());

    rsx! {
        div { class: "pane tasks-pane",
            div { class: "toolbar",
                div { class: "search-field",
                    Icon { d: icons::SEARCH }
                    input { "data-find": "", placeholder: "Filter tasks", spellcheck: "false", value: "{find}", oninput: move |e| find.set(e.value()) }
                }
                div { class: "seg small",
                    button { class: if !by_project { "on" }, onclick: move |_| s_day.set_setting(GROUP_KEY, "day"), "By day" }
                    button { class: if by_project { "on" }, onclick: move |_| s_proj.set_setting(GROUP_KEY, "project"), "By project" }
                }
                div { class: "grow" }
                span { class: "muted", "{open} open" }
            }
            AddTask { compact: false }
            if groups.is_empty() { div { class: "empty-line", if q.is_empty() { "No tasks" } else { "No matches" } } }
            for (key, head, note, day, list) in groups {
                section { key: "{key}", class: "group",
                    div { class: "group-head",
                        span { "{head}" }
                        span { class: "muted", "{note}" }
                        div { class: "grow" }
                        span { class: "muted num", "{list.iter().filter(|t| t.done).count()}/{list.len()}" }
                    }
                    TaskList { tasks: list, compact: false, day, reorderable: day.is_some() && q.is_empty() }
                }
            }
        }
    }
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("Go to", icons::TASKS, "Tasks", Action::Open(View::Widget("tasks"))).keywords("todo list"),
        Command::new("Create", icons::PLUS, "New task", Action::QuickAdd("")).keywords("todo add"),
    ]
}

fn search(db: &cc_core::Db, q: &str) -> Vec<Hit> {
    let today = cc_core::time::today();
    tasks::search(db, q)
        .into_iter()
        .map(|t| Hit {
            id: t.id,
            detail: t.project_name.clone().map_or_else(|| day_label(t.scheduled_for, today), |p| format!("{} · {p}", day_label(t.scheduled_for, today))),
            label: t.title,
        })
        .collect()
}

fn open_item(id: i64) {
    *list::EXPANDED.write() = Some(id);
}
