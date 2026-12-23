//! Weekly routine: today's blocks on the overview, and a Mon–Sun grid to edit the week that
//! repeats. Drag on empty space to add a block, drag blocks to move or resize them. A block
//! that repeats on several days is edited on all of them, or on just one ([`ALL`]).

use super::events::week::{grid_js, hour_label, lay_out, HOUR_PX};
use super::events::color_style;
use super::WidgetDef;
use crate::date_picker::TimePicker;
use crate::icons::{self, Icon};
use crate::state::{use_ui, Action, Command, Ui, View};
use crate::store::{use_store, Store};
use cc_core::model::projects::COLORS;
use cc_core::model::routine::{self, Block, DAYS};
use chrono::{Local, NaiveTime, Timelike};
use dioxus::prelude::*;

pub static DEF: WidgetDef = WidgetDef {
    id: "routine",
    title: "Routine",
    icon: icons::ROUTINE,
    full,
    commands,
    search: None,
    open_item: None,
    on_message: None,
};

static SELECTED: GlobalSignal<Option<i64>> = Signal::global(|| None);
static JUST_CREATED: GlobalSignal<Option<i64>> = Signal::global(|| None);
/// Edits to a repeating block change every day it's on (otherwise just the one day).
static ALL: GlobalSignal<bool> = Signal::global(|| true);

fn minute_now() -> i64 {
    let n = Local::now();
    (n.hour() * 60 + n.minute()) as i64
}

fn minutes(t: NaiveTime) -> i64 {
    (t.hour() * 60 + t.minute()) as i64
}

fn create(store: &Store, weekday: i64, start: i64, end: i64) {
    if let Ok(id) = store.write(|db| routine::add(db, weekday, start, end, "New block")) {
        *SELECTED.write() = Some(id);
        *JUST_CREATED.write() = Some(id);
    }
}

/// Add an hour in today's first free spot from 7:00 on.
fn new_block(store: &Store, ui: Ui) {
    let day = routine::weekday(*ui.today.peek());
    let taken = store.peek(|db| routine::for_day(db, day));
    let free = |s: &i64| taken.iter().all(|b| b.end <= *s || b.start >= s + 60);
    let start = (420..=1380).step_by(15).find(free).unwrap_or(540);
    create(store, day, start, start + 60);
    ui.open(View::Widget("routine"));
}

fn undo(ui: Ui, text: String, old: Vec<Block>) {
    ui.notify_undo(text, move |s| {
        let _ = s.write(|db| routine::restore(db, &old));
    });
}

/// " on 5 days" when a change touched more than one.
fn on_days(n: usize) -> String {
    if n > 1 { format!(" on {n} days") } else { String::new() }
}

fn delete(store: &Store, ui: Ui, block: &Block, all: bool) {
    let Ok(old) = store.write(|db| routine::delete(db, block.id, all)) else { return };
    *SELECTED.write() = None;
    undo(ui, format!("Deleted “{}”{}", block.title, on_days(old.len())), old);
}

fn reset(store: &Store, ui: Ui) {
    let Ok(old) = store.write(routine::reset) else { return };
    *SELECTED.write() = None;
    ui.notify_undo("Back to the base week", move |s| {
        let _ = s.write(|db| routine::replace_all(db, &old));
    });
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("Go to", icons::ROUTINE, "Routine", Action::Open(View::Widget("routine"))).keywords("weekly schedule time blocks habits day plan"),
        Command::new("Create", icons::PLUS, "New routine block", Action::Run(new_block)).keywords("weekly schedule time"),
    ]
}

/// One day's blocks as a list, the current one marked. `rest` leaves out the ones that are
/// over, so the overview card starts with what's on now.
#[component]
fn DayList(weekday: i64, #[props(default)] rest: bool) -> Element {
    let store = use_store();
    let ui = use_ui();
    let h12 = *ui.h12.read();
    let _minute = *ui.clock.read();
    let now = minute_now();
    let mut blocks = store.read(|db| routine::for_day(db, weekday));
    let empty = if blocks.is_empty() { format!("Nothing on {}", DAYS[weekday as usize]) } else { "Done for today".into() };
    if rest {
        blocks.retain(|b| b.end > now);
    }
    rsx! {
        div { class: "agenda compact", "data-list": "",
            if blocks.is_empty() { div { class: "muted empty-line", "{empty}" } }
            for b in blocks {
                button {
                    key: "{b.id}",
                    class: if b.is_now(now) { "ev-row now" } else if b.end <= now { "ev-row past" } else { "ev-row" },
                    "data-row": "",
                    title: "{b.time_label(h12)}",
                    onclick: move |_| { *SELECTED.write() = Some(b.id); ui.open(View::Widget("routine")); },
                    span { class: "ev-dot", style: "{color_style(b.color.as_deref())}" }
                    span { class: "ev-time", "{cc_core::model::events::fmt_time(routine::min_time(b.start), h12)}" }
                    span { class: "ev-title", "{b.title}"
                        if !b.detail.is_empty() { span { class: "rt-detail", "{b.detail}" } }
                    }
                }
            }
        }
    }
}

/// What's on now and what's left today, for a small panel.
pub fn schedule() -> Element {
    let weekday = routine::weekday(*use_ui().today.read());
    rsx! { div { class: "pane", DayList { weekday, rest: true } } }
}

fn full() -> Element {
    rsx! { RoutineView {} }
}

#[component]
fn RoutineView() -> Element {
    let store = use_store();
    let ui = use_ui();
    let today = routine::weekday(*ui.today.read());
    let selected = SELECTED().and_then(|id| store.read(|db| routine::get(db, id)));
    let (s_new, s_reset) = (store.clone(), store.clone());
    rsx! {
        div { class: "events-full with-side",
            div { class: "panel cal-main",
                div { class: "projects-toolbar",
                    span { class: "cal-title", "Every week" }
                    div { class: "grow" }
                    button { class: "btn", title: "Replace everything with the base week", onclick: move |_| reset(&s_reset, ui), "Reset" }
                    button { class: "btn primary", onclick: move |_| new_block(&s_new, ui), Icon { d: icons::PLUS } " New block" }
                }
                RoutineGrid {}
            }
            div { class: "cal-side",
                if let Some(b) = selected {
                    BlockEditor { key: "{b.id}", block: b.clone(), autofocus: JUST_CREATED() == Some(b.id) }
                }
                div { class: "panel",
                    div { class: "ag-head", span { "Today" } span { class: "muted", "{DAYS[today as usize]}" } }
                    DayList { weekday: today }
                }
            }
        }
    }
}

#[component]
fn RoutineGrid() -> Element {
    let store = use_store();
    let ui = use_ui();
    let h12 = *ui.h12.read();
    let today = routine::weekday(*ui.today.read());
    let _minute = *ui.clock.read();
    let now = minute_now();
    let blocks = store.read(routine::list);
    let from = blocks.iter().map(|b| b.start).min().unwrap_or(480).min(540) - 30;
    let selected = SELECTED();

    let s_js = store.clone();
    use_future(move || {
        let store = s_js.clone();
        async move {
            let mut bridge = document::eval(&grid_js("rt"));
            while let Ok(msg) = bridge.recv::<String>().await {
                let p: Vec<&str> = msg.split(':').collect();
                let n: Vec<i64> = p[1..].iter().filter_map(|x| x.parse().ok()).collect();
                match (p[0], n.as_slice()) {
                    ("create", [day, s, e]) => create(&store, *day, *s, *e),
                    ("place", [id, day, s, e]) => {
                        let all = *ALL.peek();
                        if let Ok(old) = store.write(|db| routine::place(db, *id, *day, *s, *e, all)) {
                            if let Some(b) = old.first() {
                                undo(ui, format!("Moved “{}”{}", b.title, on_days(old.len())), old.clone());
                            }
                        }
                        *SELECTED.write() = Some(*id);
                    }
                    ("select", [id]) => {
                        let next = if *SELECTED.peek() == Some(*id) { None } else { Some(*id) };
                        *SELECTED.write() = next;
                    }
                    _ => {}
                }
            }
        }
    });

    rsx! {
        div { class: "wk rt", style: "--hour: {HOUR_PX}px",
            div { class: "wk-head",
                div { class: "wk-gutter" }
                for (i, d) in DAYS.iter().enumerate() {
                    div { key: "{d}", class: if i as i64 == today { "wk-dayhead today" } else { "wk-dayhead" }, span { class: "wk-dow", "{&d[..3]}" } }
                }
            }
            div { class: "wk-scroll", id: "rt-scroll",
                div { class: "wk-body", id: "rt-grid", "data-h12": if h12 { "1" } else { "0" }, "data-from": "{from}",
                    div { class: "wk-hours",
                        for h in 0..24u32 {
                            div { key: "{h}", class: "wk-hour", if h > 0 { span { "{hour_label(h, h12)}" } } }
                        }
                    }
                    for day in 0..7i64 {
                        div { key: "{day}", class: if day == today { "wk-col today" } else { "wk-col" }, "data-date": "{day}",
                            for (b, s, e, lane, lanes) in lay_out(blocks.iter().filter(|b| b.weekday == day).map(|b| (b.clone(), b.start, b.end)).collect()) {
                                {
                                    let top = s * HOUR_PX / 60;
                                    // A hairline between blocks that follow each other.
                                    let height = ((e - s) * HOUR_PX / 60 - 2).max(12);
                                    let w = 100.0 / lanes as f64;
                                    let left = w * lane as f64;
                                    let time = b.time_label(h12);
                                    let short = height < 32;
                                    let class = format!("wk-ev{}{}{}", if selected == Some(b.id) { " sel" } else { "" }, if short { " short" } else { "" }, if !short && height < 50 { " tight" } else { "" });
                                    let tip = if b.detail.is_empty() { format!("{} · {time}", b.title) } else { format!("{}: {} · {time}", b.title, b.detail) };
                                    rsx! {
                                        div {
                                            key: "{b.id}",
                                            class: "{class}",
                                            style: "top: {top}px; height: {height}px; left: calc({left}% + 2px); width: calc({w}% - 6px); {color_style(b.color.as_deref())}",
                                            "data-ev-id": "{b.id}",
                                            "data-start": "{s}",
                                            "data-end": "{e}",
                                            "data-manual": "1",
                                            title: "{tip}",
                                            div { class: "wk-ev-title", "{b.title}" }
                                            if !b.detail.is_empty() && !short { div { class: "rt-block-detail", "{b.detail}" } }
                                            if height >= 60 { div { class: "wk-ev-time", "{time}" } }
                                            div { class: "wk-resize" }
                                        }
                                    }
                                }
                            }
                            if day == today {
                                div { class: "wk-now", "data-min": "{now}", style: "top: {now * HOUR_PX / 60}px" }
                            }
                        }
                    }
                    div { class: "wk-overlay", id: "rt-overlay" }
                }
            }
        }
    }
}

#[component]
fn BlockEditor(block: Block, autofocus: bool) -> Element {
    let store = use_store();
    let ui = use_ui();
    let h12 = *ui.h12.read();
    let id = block.id;
    let start = block.start;
    let day = DAYS[block.weekday as usize];
    let on = store.read(|db| routine::days(db, &block));
    let repeats = on.len() > 1;
    let all = ALL() && repeats;
    let mut title = use_signal(|| block.title.clone());
    let mut detail = use_signal(|| block.detail.clone());
    let (s_title, s_start, s_end, s_detail, s_del) = (store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let b_del = block.clone();
    let color = block.color.clone();
    let all_label = if on == [0, 1, 2, 3, 4] {
        "Every weekday".to_string()
    } else if on.len() == 7 {
        "Every day".into()
    } else {
        format!("All {} days", on.len())
    };

    rsx! {
        aside { class: "panel event-editor",
            div { class: "pd-head",
                input {
                    class: "pd-name", value: "{title}", spellcheck: "false",
                    onmounted: move |e| async move {
                        if autofocus {
                            *JUST_CREATED.write() = None;
                            let _ = e.set_focus(true).await;
                            document::eval("document.activeElement?.select?.()");
                        }
                    },
                    oninput: move |e| {
                        title.set(e.value());
                        if !e.value().trim().is_empty() {
                            let _ = s_title.write(|db| routine::set_title(db, id, &e.value(), all));
                        }
                    },
                }
                button { class: "icon-btn", title: "Close", onclick: move |_| *SELECTED.write() = None, Icon { d: icons::CLOSE } }
            }
            if repeats {
                div { class: "pd-field",
                    span { class: "pd-label", "Change it on" }
                    div { class: "seg small rt-scope",
                        button { class: if all { "on" }, onclick: move |_| *ALL.write() = true, "{all_label}" }
                        button { class: if !all { "on" }, onclick: move |_| *ALL.write() = false, "Just {day}" }
                    }
                }
            }
            div { class: "ev-fields",
                div { class: "pd-field",
                    span { class: "pd-label", "Start" }
                    TimePicker { value: Some(routine::min_time(block.start)),
                        onchange: move |t: Option<NaiveTime>| if let Some(t) = t { let _ = s_start.write(|db| routine::set_start(db, id, minutes(t), all)); } }
                }
                div { class: "pd-field",
                    span { class: "pd-label", "End" }
                    TimePicker { value: Some(routine::min_time(block.end)),
                        onchange: move |t: Option<NaiveTime>| if let Some(t) = t {
                            // The 12-hour picker sets the hour before AM/PM: "3" for a block
                            // starting at 12:30 PM means 3 PM.
                            let m = minutes(t);
                            let m = if h12 && m > 0 && m <= start && m < 720 { m + 720 } else { m };
                            let _ = s_end.write(|db| routine::set_end(db, id, m, all));
                        } }
                }
            }
            label { class: "pd-field",
                span { class: "pd-label", "What for on {day}" }
                textarea { class: "pd-input", rows: 2, value: "{detail}",
                    oninput: move |e| { detail.set(e.value()); let _ = s_detail.write(|db| routine::set_detail(db, id, &e.value())); } }
            }
            div { class: "pd-field",
                span { class: "pd-label", "Repeats on" }
                div { class: "rt-days",
                    for (i, name) in DAYS.iter().enumerate() {
                        {
                            let i = i as i64;
                            let is_on = on.contains(&i);
                            let own = i == block.weekday;
                            let s = store.clone();
                            let t = block.title.clone();
                            rsx! {
                                button {
                                    key: "{name}",
                                    class: if is_on { "rt-day on" } else { "rt-day" },
                                    title: "{name}",
                                    disabled: own,
                                    onclick: move |_| {
                                        if let Ok(old) = s.write(|db| routine::set_day(db, id, i, !is_on)) {
                                            if !old.is_empty() { undo(ui, format!("Took “{t}” off {name}"), old); }
                                        }
                                    },
                                    "{&name[..2]}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "pd-field",
                span { class: "pd-label", "Color" }
                div { class: "swatches",
                    for c in std::iter::once(None).chain(COLORS.iter().copied().map(Some)) {
                        {
                            let s = store.clone();
                            let on = color.as_deref() == c;
                            let class = format!("swatch{}{}", if c.is_none() { " default" } else { "" }, if on { " on" } else { "" });
                            rsx! {
                                button {
                                    key: "{c.unwrap_or(\"default\")}",
                                    class: "{class}",
                                    style: c.map(|c| format!("background: {c}")),
                                    title: c.unwrap_or("Default"),
                                    onclick: move |_| { let _ = s.write(|db| routine::set_color(db, id, c, all)); },
                                }
                            }
                        }
                    }
                }
            }
            div { class: "pd-footer",
                div { class: "grow" }
                button { class: "btn danger", onclick: move |_| delete(&s_del, ui, &b_del, all),
                    if all { "Delete {all_label.to_lowercase()}" } else if repeats { "Delete {day}" } else { "Delete" }
                }
            }
        }
    }
}
