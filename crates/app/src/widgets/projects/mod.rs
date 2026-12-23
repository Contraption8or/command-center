//! Projects: a table with progress, status and next step you can edit in place, an inspector
//! with linked tasks and notes, and a small status panel.

mod detail;

use super::{Hit, ProgressBar, WidgetDef};
use crate::icons::{self, Icon};
use crate::state::{use_ui, Action, Command, Ui, View};
use crate::store::{use_store, Store};
use cc_core::model::projects::{self, status_label, Project, STATUSES};
use dioxus::prelude::*;

pub static DEF: WidgetDef = WidgetDef {
    id: "projects",
    title: "Projects",
    icon: icons::PROJECTS,
    full,
    commands,
    search: Some(search),
    open_item: Some(open_item),
    on_message: None,
};

/// Project open in the detail panel.
pub static SELECTED: GlobalSignal<Option<i64>> = Signal::global(|| None);
/// Set when a project was just created, so its name field takes focus.
static JUST_CREATED: GlobalSignal<Option<i64>> = Signal::global(|| None);
/// Board filter: `None` = all statuses.
static FILTER: GlobalSignal<Option<&'static str>> = Signal::global(|| None);

pub fn new_project(store: &Store, ui: Ui) {
    let status = FILTER().filter(|s| *s != "done").unwrap_or("planned");
    if let Ok(id) = store.write(|db| {
        let id = projects::add(db, "New project", status)?;
        projects::set_from_tasks(db, id, true)?;
        Ok(id)
    }) {
        *SELECTED.write() = Some(id);
        *JUST_CREATED.write() = Some(id);
        ui.open(View::Widget("projects"));
    }
}

/// Open projects and how far along each is, for a small panel.
pub fn status() -> Element {
    let store = use_store();
    let ui = use_ui();
    let list: Vec<Project> = store
        .read(projects::list)
        .into_iter()
        .filter(|p| matches!(p.status.as_str(), "active" | "planned" | "paused"))
        .collect();
    rsx! {
        div { class: "pane",
            NewProject {}
            if list.is_empty() { div { class: "empty-line", "No open projects" } }
            for p in list {
                button {
                    key: "{p.id}",
                    class: "track",
                    onclick: move |_| { *SELECTED.write() = Some(p.id); ui.open(View::Widget("projects")); },
                    div { class: "track-top",
                        i { class: "dot", style: "background: {p.color}" }
                        span { class: "ell", "{p.name}" }
                        div { class: "grow" }
                        span { class: "muted num", "{p.tasks_done}/{p.tasks_open + p.tasks_done} tasks" }
                        b { class: "track-n num", "{p.percent()}%" }
                    }
                    ProgressBar { pct: p.percent(), color: p.color.clone() }
                    if !p.next_action.is_empty() { div { class: "track-next", Icon { d: icons::ARROW_RIGHT } span { class: "ell", "{p.next_action}" } } }
                }
            }
        }
    }
}

/// The project form: a name and where it stands. Progress starts out counting its tasks.
#[component]
fn NewProject() -> Element {
    let store = use_store();
    let mut name = use_signal(String::new);
    let mut status = use_signal(|| "active");
    let mut add = move || {
        let n = name.peek().trim().to_string();
        let st = *status.peek();
        if n.is_empty() {
            return;
        }
        if let Ok(id) = store.write(|db| {
            let id = projects::add(db, &n, st)?;
            projects::set_from_tasks(db, id, true)?;
            Ok(id)
        }) {
            name.set(String::new());
            *SELECTED.write() = Some(id);
        }
    };
    let mut add2 = add.clone();
    rsx! {
        div { class: "form",
            div { class: "form-main",
                input { class: "input", placeholder: "Add a project", spellcheck: "false", value: "{name}",
                    oninput: move |e| name.set(e.value()),
                    onkeydown: move |e| if e.key() == Key::Enter { add(); } }
            }
            StatusSelect { value: status().to_string(), onchange: move |s| status.set(s) }
            button { class: "btn primary", disabled: name.read().trim().is_empty(), onclick: move |_| add2(), "Add" }
        }
    }
}

#[component]
fn StatusSelect(value: String, onchange: EventHandler<&'static str>) -> Element {
    rsx! {
        select { class: "input", title: "Status",
            onclick: move |e| e.stop_propagation(),
            onchange: move |e| if let Some(s) = STATUSES.into_iter().find(|s| *s == e.value()) { onchange.call(s); },
            for s in STATUSES { option { value: "{s}", selected: value == s, "{status_label(s)}" } }
        }
    }
}

fn full() -> Element {
    let store = use_store();
    let today = *use_ui().today.read();
    let mon = cc_core::model::habits::week_start(today);
    let (all, week) = store.read(|db| (projects::list(db), cc_core::model::progress::done_by_project(db, mon)));
    let filter = FILTER();
    let selected = SELECTED().and_then(|id| all.iter().find(|p| p.id == id).cloned());
    let count = |s: &str| all.iter().filter(|p| p.status == s).count();
    let shown: Vec<Project> = all.iter().filter(|p| filter.is_none_or(|f| p.status == f)).cloned().collect();

    rsx! {
        div { class: if selected.is_some() { "with-inspector on" } else { "with-inspector" },
            div { class: "pane",
                div { class: "toolbar",
                    div { class: "seg small",
                        button { class: if filter.is_none() { "on" }, onclick: move |_| *FILTER.write() = None, "All {all.len()}" }
                        for s in STATUSES {
                            button {
                                class: if filter == Some(s) { "on" },
                                onclick: move |_| *FILTER.write() = Some(s),
                                "{status_label(s)} {count(s)}"
                            }
                        }
                    }
                }
                NewProject {}
                if shown.is_empty() { div { class: "empty-line", "No projects" } }
                if !shown.is_empty() {
                    div { class: "ptable",
                        div { class: "pt-row pt-head",
                            span { "Project" } span { "Status" } span { "Progress" } span { "Tasks" } span { "This week" } span { "Next step" }
                        }
                        for p in shown { ProjectRow { key: "{p.id}", week: week.get(&p.id).copied().unwrap_or(0), project: p } }
                    }
                }
            }
            if let Some(p) = selected.clone() {
                detail::ProjectDetail { key: "{p.id}", project: p, autofocus: JUST_CREATED() == SELECTED() }
            }
        }
    }
}

#[component]
fn ProjectRow(project: Project, week: i64) -> Element {
    let store = use_store();
    let p = project;
    let id = p.id;
    let total = p.tasks_open + p.tasks_done;
    let mut next = use_signal(|| p.next_action.clone());
    // Follow edits made in the inspector while this box isn't being typed in.
    let mut seen = use_signal(|| p.next_action.clone());
    if *seen.peek() != p.next_action {
        seen.set(p.next_action.clone());
        next.set(p.next_action.clone());
    }
    let (s_status, s_next) = (store.clone(), store);
    rsx! {
        div {
            class: if SELECTED() == Some(id) { "pt-row sel" } else { "pt-row" },
            tabindex: 0,
            onclick: move |_| { let cur = SELECTED(); *SELECTED.write() = if cur == Some(id) { None } else { Some(id) }; },
            onkeydown: move |e| if e.key() == Key::Enter { *SELECTED.write() = Some(id); },
            div { class: "pt-name", i { class: "dot", style: "background: {p.color}" } span { class: "ell", "{p.name}" } }
            StatusSelect { value: p.status.clone(), onchange: move |s| { let _ = s_status.write(|db| projects::set_status(db, id, s)); } }
            div { class: "pt-prog", ProgressBar { pct: p.percent(), color: p.color.clone() } b { class: "num", "{p.percent()}%" } }
            span { class: "num", if total == 0 { "–" } else { "{p.tasks_done}/{total}" } }
            span { class: "num", if week > 0 { "{week} done" } else { "–" } }
            input { class: "input", value: "{next}", placeholder: "Next step", spellcheck: "false",
                onclick: move |e| e.stop_propagation(),
                onkeydown: move |e| e.stop_propagation(),
                oninput: move |e| { next.set(e.value()); seen.set(e.value()); let _ = s_next.write(|db| projects::set_next_action(db, id, &e.value())); } }
        }
    }
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("Go to", icons::PROJECTS, "Projects", Action::Open(View::Widget("projects"))),
        Command::new("Create", icons::PLUS, "New project", Action::Run(new_project)),
    ]
}

fn search(db: &cc_core::Db, q: &str) -> Vec<Hit> {
    projects::search(db, q)
        .into_iter()
        .map(|p| Hit { id: p.id, detail: status_label(&p.status).to_string(), label: p.name })
        .collect()
}

fn open_item(id: i64) {
    *SELECTED.write() = Some(id);
    *FILTER.write() = None;
}
