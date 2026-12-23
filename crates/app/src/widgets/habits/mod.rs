//! Habits & goals: check-ins with streaks and heatmaps; goals with pace tracking.

pub(crate) mod goals;
mod habit;

pub use habit::streak_text;

use super::{Hit, WidgetDef};
use crate::icons;
use crate::state::{use_ui, Action, Command, Ui, View};
use crate::store::{use_store, Store};
use cc_core::model::goals as goal_model;
use cc_core::model::habits;
use cc_core::model::projects::COLORS;
use chrono::Duration;
use dioxus::prelude::*;

pub static DEF: WidgetDef = WidgetDef {
    id: "habits",
    title: "Habits & goals",
    icon: icons::HABITS,
    full,
    commands,
    search: Some(search),
    open_item: Some(open_item),
    on_message: None,
};

/// Habit or goal whose editor is open. Goals use negative ids to share one slot.
pub static EDITING: GlobalSignal<Option<i64>> = Signal::global(|| None);
/// Item just created: its name field takes focus once.
pub static JUST_CREATED: GlobalSignal<Option<i64>> = Signal::global(|| None);

pub fn new_habit(store: &Store, ui: Ui) {
    let n = store.peek(|db| habits::list(db, true).len());
    if let Ok(id) = store.write(|db| habits::add(db, "New habit", "daily", 1, COLORS[(n + 1) % COLORS.len()])) {
        *EDITING.write() = Some(id);
        *JUST_CREATED.write() = Some(id);
        ui.open(View::Widget("habits"));
    }
}

pub fn new_goal(store: &Store, ui: Ui) {
    let today = *ui.today.peek();
    let input = goal_model::GoalInput {
        title: "New goal".into(),
        unit: String::new(),
        start: 0.0,
        current: 0.0,
        target: 100.0,
        deadline: Some(today + Duration::days(90)),
        project_id: None,
    };
    if let Ok(id) = store.write(|db| goal_model::add(db, &input)) {
        *EDITING.write() = Some(-id);
        *JUST_CREATED.write() = Some(-id);
        ui.open(View::Widget("habits"));
    }
}

/// This week, Monday to Sunday, one row per habit: click a day to check it.
pub fn tracker() -> Element {
    let store = use_store();
    let hs = store.read(|db| habits::list(db, false));
    rsx! {
        div { class: "pane",
            NewHabit {}
            if hs.is_empty() { div { class: "empty-line", "No habits" } }
            if !hs.is_empty() { habit::WeekGrid { habits: hs } }
        }
    }
}

/// The habit form: what, and how often.
#[component]
fn NewHabit() -> Element {
    let store = use_store();
    let mut name = use_signal(String::new);
    // Times a week; 7 = every day.
    let mut times = use_signal(|| 7i64);
    let mut add = move || {
        let n = name.peek().trim().to_string();
        if n.is_empty() {
            return;
        }
        let t = *times.peek();
        let color = COLORS[store.peek(|db| habits::list(db, true).len()) % COLORS.len()];
        if store.write(|db| habits::add(db, &n, if t == 7 { "daily" } else { "weekly" }, if t == 7 { 1 } else { t }, color)).is_ok() {
            name.set(String::new());
        }
    };
    let mut add2 = add.clone();
    rsx! {
        div { class: "form",
            div { class: "form-main",
                input { class: "input", placeholder: "Add a habit", spellcheck: "false", value: "{name}",
                    oninput: move |e| name.set(e.value()),
                    onkeydown: move |e| if e.key() == Key::Enter { add(); } }
            }
            select { class: "input", title: "How often",
                onchange: move |e| if let Ok(n) = e.value().parse() { times.set(n); },
                option { value: "7", selected: times() == 7, "Every day" }
                for n in 1..7i64 { option { value: "{n}", selected: times() == n, "{n}× a week" } }
            }
            button { class: "btn primary", disabled: name.read().trim().is_empty(), onclick: move |_| add2(), "Add" }
        }
    }
}

/// The goal form: a number to reach, where it is now, and by when.
#[component]
fn NewGoal() -> Element {
    let store = use_store();
    let ui = use_ui();
    let mut title = use_signal(String::new);
    let mut now = use_signal(String::new);
    let mut target = use_signal(String::new);
    let mut unit = use_signal(String::new);
    let mut deadline = use_signal(|| None::<chrono::NaiveDate>);
    let num = |s: &str| s.trim().replace(',', "").parse::<f64>().ok();
    let ready = !title.read().trim().is_empty() && num(&target.read()).is_some();
    let add = move |_| {
        let (Some(to), at) = (num(&target.peek()), num(&now.peek()).unwrap_or(0.0)) else { return };
        let input = goal_model::GoalInput {
            title: title.peek().clone(),
            unit: unit.peek().clone(),
            start: 0.0,
            current: at,
            target: to,
            deadline: *deadline.peek(),
            project_id: None,
        };
        match store.write(|db| goal_model::add(db, &input)) {
            Ok(_) => {
                for mut s in [title, now, target, unit] {
                    s.set(String::new());
                }
                deadline.set(None);
            }
            Err(e) => ui.error(format!("Couldn't add the goal: {e}")),
        }
    };
    rsx! {
        div { class: "form goal",
            div { class: "form-main", input { class: "input", placeholder: "Add a goal", spellcheck: "false", value: "{title}", oninput: move |e| title.set(e.value()) } }
            input { class: "input short", inputmode: "decimal", placeholder: "Now", value: "{now}", oninput: move |e| now.set(e.value()) }
            input { class: "input short", inputmode: "decimal", placeholder: "Target", value: "{target}", oninput: move |e| target.set(e.value()) }
            input { class: "input short", placeholder: "Unit", spellcheck: "false", value: "{unit}", oninput: move |e| unit.set(e.value()) }
            crate::date_picker::DatePicker { value: deadline(), clearable: true, placeholder: "Deadline", onchange: move |d| deadline.set(d) }
            button { class: "btn primary", disabled: !ready, onclick: add, "Add" }
        }
    }
}

fn full() -> Element {
    let store = use_store();
    let (all, gs) = store.read(|db| (habits::list(db, true), goal_model::list(db)));
    let (active, archived): (Vec<_>, Vec<_>) = all.into_iter().partition(|h| !h.archived);
    let n_archived = archived.len();
    let mut show_archived = use_signal(|| false);

    rsx! {
        div { class: "hg-full",
            section { class: "panel",
                div { class: "panel-head",
                    h3 { "Habits" }
                    span { class: "muted", "{active.len()}" }
                    div { class: "grow" }
                }
                NewHabit {}
                if !active.is_empty() { habit::WeekGrid { habits: active.clone() } }
                if active.is_empty() { div { class: "muted empty-line", "No habits yet" } }
                for h in active { habit::HabitBlock { key: "{h.id}", habit: h } }
                if n_archived > 0 {
                    button { class: "done-toggle", onclick: move |_| show_archived.toggle(),
                        if show_archived() { "Hide archived ({n_archived})" } else { "Show archived ({n_archived})" }
                    }
                    if show_archived() {
                        for h in archived { habit::HabitBlock { key: "{h.id}", habit: h } }
                    }
                }
            }
            section { class: "panel",
                div { class: "panel-head",
                    h3 { "Goals" }
                    span { class: "muted", "{gs.len()}" }
                    div { class: "grow" }
                }
                NewGoal {}
                if gs.is_empty() { div { class: "muted empty-line", "No goals yet" } }
                div { class: "goal-list",
                    for g in gs { goals::GoalCard { key: "{g.id}", goal: g } }
                }
            }
        }
    }
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("Go to", icons::HABITS, "Habits & goals", Action::Open(View::Widget("habits"))).keywords("streak goal"),
        Command::new("Create", icons::PLUS, "New habit", Action::Run(new_habit)).keywords("routine streak"),
        Command::new("Create", icons::PLUS, "New goal", Action::Run(new_goal)).keywords("target"),
    ]
}

fn search(db: &cc_core::Db, q: &str) -> Vec<Hit> {
    let today = cc_core::time::today();
    let mut out: Vec<Hit> = habits::search(db, q)
        .into_iter()
        .map(|h| {
            let s = h.stats(today);
            Hit { id: h.id, detail: habit::streak_text(&h, s.current), label: h.name }
        })
        .collect();
    out.extend(goal_model::search(db, q).into_iter().map(|g| Hit { id: -g.id, detail: format!("Goal · {}%", g.percent()), label: g.title }));
    out
}

fn open_item(id: i64) {
    *EDITING.write() = Some(id);
}
