//! The pop-out: a small window that can stay on top of other apps, with today's to-do list,
//! habits, projects and schedule. It shares the open database with the main window, so a change
//! in either shows in both.

use crate::icons::{self, Icon};
use crate::panels::PanelBody;
use crate::state::{Toast, Ui, View};
use crate::store::{use_store, use_window_sync, Store};
use crate::theme;
use crate::widgets::tasks::list::create_task;
use crate::widgets::tasks::{day_label, DayMeter};
use cc_core::model::tasks::{self, Task};
use cc_core::Db;
use dioxus::desktop::tao::dpi::{PhysicalPosition, PhysicalSize};
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_window, use_wry_event_handler, DesktopService, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use futures_channel::mpsc::{unbounded, UnboundedSender};
use futures_util::StreamExt;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

const BOUNDS_KEY: &str = "mini.window";
const PIN_KEY: &str = "mini.on_top";
const TAB_KEY: &str = "mini.tab";
const TABS: [(&str, &str); 4] = [("todo", "To-do"), ("habits", "Habits"), ("projects", "Projects"), ("schedule", "Schedule")];

thread_local! {
    /// The open window. Weak: holding on to it would keep it from closing.
    static OPEN: RefCell<Weak<DesktopService>> = const { RefCell::new(Weak::new()) };
    static OPENING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Tells the main window what to show.
    static MAIN: RefCell<Option<UnboundedSender<(View, Option<i64>)>>> = const { RefCell::new(None) };
    /// The database handed to the window as it starts.
    static BOOT: RefCell<Option<Rc<RefCell<Db>>>> = const { RefCell::new(None) };
}

pub fn close() {
    if let Some(w) = OPEN.with_borrow(Weak::upgrade) {
        w.close();
    }
}

/// Open the pop-out, or bring it forward if it's already open.
pub fn open(store: &Store, _: Ui) {
    if let Some(w) = OPEN.with_borrow(Weak::upgrade) {
        w.set_minimized(false);
        w.set_focus();
        return;
    }
    if OPENING.replace(true) {
        return;
    }
    BOOT.set(Some(store.shared()));
    let theme = store.peek(theme::current);
    let mut window = WindowBuilder::new()
        .with_title(if cfg!(debug_assertions) { "Command Center Mini (dev)" } else { "Command Center Mini" })
        .with_window_icon(Some(crate::window_state::icon()))
        .with_min_inner_size(LogicalSize::new(260.0, 240.0))
        .with_inner_size(LogicalSize::new(340.0, 520.0))
        .with_always_on_top(store.setting(PIN_KEY).as_deref() != Some("0"))
        .with_decorations(false);
    #[cfg(windows)]
    {
        use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;
        window = window.with_undecorated_shadow(false);
    }
    let main = dioxus::desktop::window();
    let saved: Vec<i32> = store.setting(BOUNDS_KEY).unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
    if let [x, y, w, h] = saved[..] {
        window = window.with_inner_size(PhysicalSize::new(w.max(200) as u32, h.max(200) as u32));
        // Only if that spot is still on a screen.
        let on_screen = main.available_monitors().any(|m| {
            let (p, s) = (m.position(), m.size());
            x + 60 > p.x && x + 60 < p.x + s.width as i32 && y + 10 > p.y && y + 40 < p.y + s.height as i32
        });
        if on_screen {
            window = window.with_position(PhysicalPosition::new(x, y));
        }
    }
    let data = store.peek(|db| db.path().to_path_buf());
    let config = crate::config(&data, theme.bg_rgb()).with_window(window);
    let pending = main.new_window(VirtualDom::new(Mini), config);
    spawn(async move {
        let w = pending.await;
        OPEN.set(Rc::downgrade(&w));
        OPENING.set(false);
    });
}

/// Main window: show what was opened from the pop-out.
pub fn use_requests() {
    let ui = crate::state::use_ui();
    let win = use_window();
    use_future(move || {
        let win = win.clone();
        async move {
            let (tx, mut rx) = unbounded();
            MAIN.set(Some(tx));
            while let Some((view, project)) = rx.next().await {
                if project.is_some() {
                    *crate::widgets::projects::SELECTED.write() = project;
                }
                ui.open(view);
                win.set_minimized(false);
                win.set_focus();
            }
        }
    });
}

#[component]
fn Mini() -> Element {
    let store = use_context_provider(|| Store::over(BOOT.take().expect("database handed over in open()")));
    let ui = use_context_provider(|| Ui {
        view: Signal::new(View::Widget("mini")),
        theme: Signal::new(store.peek(theme::current)),
        today: Signal::new(cc_core::time::today()),
        h12: Signal::new(store.setting("clock").as_deref() != Some("24")),
        clock: Signal::new(chrono::Utc::now().timestamp() / 60),
        time_menu: Signal::new(None),
        palette: Signal::new(false),
        quick_add: Signal::new(None),
        summoned: Signal::new(false),
        toast: Signal::new(None),
    });
    use_window_sync();
    crate::window_state::use_themed_titlebar();
    use_bounds();

    // Something opened from here (a project, say) shows in the main window.
    use_effect(move || {
        let v = *ui.view.read();
        if v != View::Widget("mini") {
            let project = crate::widgets::projects::SELECTED.peek().to_owned();
            MAIN.with_borrow(|m| m.as_ref().map(|tx| tx.unbounded_send((v, project))));
            let mut view = ui.view;
            view.set(View::Widget("mini"));
        }
    });

    // Follow the main window's theme and clock.
    let s = store.clone();
    use_effect(move || {
        let (t, h12) = s.read(|db| (theme::current(db), db.setting("clock").as_deref() != Some("24")));
        let (mut theme, mut clock) = (ui.theme, ui.h12);
        if *theme.peek() != t {
            theme.set(t);
        }
        if *clock.peek() != h12 {
            clock.set(h12);
        }
    });
    use_future(move || async move {
        let mut tick = document::eval("setInterval(() => dioxus.send(0), 15000); document.addEventListener('contextmenu', (e) => { if (!e.target.closest('input')) e.preventDefault(); }); await new Promise(() => {});");
        while tick.recv::<i32>().await.is_ok() {
            let (mut clock, mut today) = (ui.clock, ui.today);
            let minute = chrono::Utc::now().timestamp() / 60;
            if *clock.peek() != minute {
                clock.set(minute);
            }
            let now = cc_core::time::today();
            if *today.peek() != now {
                today.set(now);
            }
        }
    });

    let win = use_window();
    let mut pinned = use_signal(|| store.setting(PIN_KEY).as_deref() != Some("0"));
    let mut tab = use_signal(|| store.setting(TAB_KEY).filter(|t| TABS.iter().any(|x| x.0 == t)).unwrap_or_else(|| "todo".into()));
    let (w_drag, w_pin, w_close) = (win.clone(), win.clone(), win);
    let (s_pin, s_tab, s_undo) = (store.clone(), store.clone(), store.clone());
    let vars = ui.theme.read().vars();
    let tab_id = tab.read().clone();
    let toast: Option<Toast> = ui.toast.read().clone();

    rsx! {
        style { ":root{{{vars}}}" }
        div { class: "app mini",
            header { class: "mini-head", onmousedown: move |_| { let _ = w_drag.drag_window(); },
                span { "{ui.today.read().format(\"%A, %b %-d\")}" }
                div { class: "grow" }
                button { class: if pinned() { "dock-btn on" } else { "dock-btn" }, title: if pinned() { "Stays on top" } else { "Keep on top" },
                    onmousedown: move |e| e.stop_propagation(),
                    onclick: move |_| {
                        let next = !pinned();
                        pinned.set(next);
                        w_pin.set_always_on_top(next);
                        s_pin.set_setting_quiet(PIN_KEY, if next { "1" } else { "0" });
                    },
                    Icon { d: icons::PIN }
                }
                button { class: "dock-btn", title: "Close", onmousedown: move |e| e.stop_propagation(), onclick: move |_| w_close.close(), Icon { d: icons::CLOSE } }
            }
            nav { class: "mini-tabs",
                for (id, label) in TABS {
                    {
                        let s = s_tab.clone();
                        rsx! {
                            button { key: "{id}", class: if *tab.read() == id { "on" }, onclick: move |_| { tab.set(id.into()); s.set_setting_quiet(TAB_KEY, id); }, "{label}" }
                        }
                    }
                }
            }
            div { class: "dock-body mini-body", key: "{tab_id}",
                match tab_id.as_str() {
                    "habits" => rsx! { PanelBody { id: "tracker" } },
                    "projects" => rsx! { PanelBody { id: "status" } },
                    "schedule" => rsx! { PanelBody { id: "schedule" } },
                    _ => rsx! { Todo {} },
                }
            }
            if let Some(t) = toast {
                div { key: "{t.id}", class: if t.error { "toast error" } else if t.undo.is_some() { "toast with-action" } else { "toast" },
                    onanimationend: move |_| { let mut s = ui.toast; s.set(None); },
                    span { "{t.text}" }
                    if t.undo.is_some() { button { class: "toast-btn", onclick: move |_| ui.undo(&s_undo), "Undo" } }
                }
            }
        }
    }
}

#[component]
fn Todo() -> Element {
    let store = use_store();
    let ui = use_context::<Ui>();
    let today = *ui.today.read();
    let list = store.read(|db| tasks::for_day(db, today));
    let mut text = use_signal(String::new);
    let s_add = store.clone();
    rsx! {
        div { class: "pane",
            DayMeter { tasks: list.clone() }
            input { class: "input", placeholder: "Add a task", spellcheck: "false", value: "{text}",
                oninput: move |e| text.set(e.value()),
                onkeydown: move |e| if e.key() == Key::Enter && create_task(&s_add, ui, &text.peek().clone(), today, None) { text.set(String::new()); } }
            if list.is_empty() { div { class: "empty-line", "Nothing planned" } }
            div { class: "mini-list", for t in list { Row { key: "{t.id}", task: t } } }
        }
    }
}

/// A to-do row: check it, or click its text to change it.
#[component]
fn Row(task: Task) -> Element {
    let store = use_store();
    let ui = use_context::<Ui>();
    let today = *ui.today.read();
    let id = task.id;
    let (done, steps) = (task.done, task.has_steps());
    let mut editing = use_signal(|| None::<String>);
    let (s_check, s_back, s_name, s_del) = (store.clone(), store.clone(), store.clone(), store);
    let save = move || {
        if let Some(t) = editing.peek().clone() {
            let _ = s_name.write(|db| tasks::set_title(db, id, &t));
        }
        editing.set(None);
    };
    let (mut save1, mut save2) = (save.clone(), save);
    let title = task.title.clone();
    rsx! {
        div { class: if done { "mini-row done" } else { "mini-row" },
            button { class: if done { "box on" } else { "box" }, title: if done { "Mark not done" } else if steps { "Check off a step (right-click to undo one)" } else { "Mark done" },
                onclick: move |_| { let _ = s_check.write(|db| if steps && !done { tasks::step(db, id, 1) } else { tasks::set_done(db, id, !done) }); },
                oncontextmenu: move |_| if steps { let _ = s_back.write(|db| tasks::step(db, id, -1)); },
                Icon { d: icons::CHECK }
            }
            if let Some(v) = editing() {
                input { class: "input", value: "{v}", spellcheck: "false",
                    onmounted: move |e| async move { let _ = e.set_focus(true).await; },
                    oninput: move |e| editing.set(Some(e.value())),
                    onblur: move |_| save1(),
                    onkeydown: move |e| match e.key() { Key::Enter => save2(), Key::Escape => editing.set(None), _ => {} } }
            } else {
                span { class: "mini-title", onclick: move |_| editing.set(Some(title.clone())), "{task.title}" }
                if let Some(c) = &task.project_color { i { class: "dot", title: task.project_name.clone().unwrap_or_default(), style: "background: {c}" } }
                if steps { span { class: "muted num", "{task.steps_done}/{task.steps_total}" } }
                if let Some(d) = task.due_date.filter(|_| !done) { span { class: if d <= today { "chip warn" } else { "chip" }, "Due {day_label(d, today)}" } }
                button { class: "icon-btn", title: "Delete",
                    onclick: move |_| if let Ok(Some(t)) = s_del.write(|db| tasks::delete(db, id)) {
                        ui.notify_undo(format!("Deleted “{}”", t.title), move |s| { let _ = s.write(|db| tasks::restore(db, &t)); });
                    },
                    Icon { d: icons::CLOSE }
                }
            }
        }
    }
}

/// Remember where the window was left.
fn use_bounds() {
    let store = use_store();
    let win = use_window();
    use_wry_event_handler(move |event, _| {
        let Event::WindowEvent { window_id, event: WindowEvent::Moved(_) | WindowEvent::Resized(_), .. } = event else { return };
        if *window_id != win.id() || win.is_minimized() {
            return;
        }
        if let Ok(p) = win.outer_position() {
            let s = win.inner_size();
            store.set_setting_quiet(BOUNDS_KEY, &format!("{},{},{},{}", p.x, p.y, s.width, s.height));
        }
    });
}
