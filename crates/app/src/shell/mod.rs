//! App frame: side rail, top bar with the workspace switcher, docked panels and overlays.

mod color;
mod dock;
mod keys;
mod layout;
mod palette;
mod quick_add;
mod settings;
mod themes;
mod time_menu;

pub(crate) use dock::focus as focus_panel;
pub(crate) use keys::open_url;

use crate::icons::{self, Icon};
use crate::state::{use_ui, Action, Command, Ui, View};
use crate::store::use_store;
use crate::theme;
use crate::widgets::REGISTRY;
use dioxus::prelude::*;

/// Shortcut shown for each module, by its place in the rail.
const CTRL: [&str; 9] = ["Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4", "Ctrl+5", "Ctrl+6", "Ctrl+7", "Ctrl+8", "Ctrl+9"];

pub fn shortcut_of(id: &str) -> Option<&'static str> {
    REGISTRY.iter().position(|w| w.id == id).and_then(|i| CTRL.get(i).copied())
}

#[component]
pub fn Shell() -> Element {
    let store = use_store();
    let ui = use_context_provider(|| Ui {
        view: Signal::new(View::Workspace),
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
    // A failed save anywhere shows up as an error toast instead of being lost quietly.
    let save_error = store.error;
    use_effect(move || {
        if let Some(e) = save_error() {
            ui.error(format!("Couldn't save: {e}"));
        }
    });
    crate::store::use_window_sync();
    crate::mini::use_requests();
    crate::reminders::use_reminders();
    crate::phone::use_phone_bridge();
    keys::use_key_bridge();
    keys::use_global_quick_add();
    dock::use_dock_bridge();
    crate::window_state::use_window_persistence();
    crate::window_state::use_ui_scale();
    crate::window_state::use_themed_titlebar();
    crate::updates::use_startup_check();

    let vars = ui.theme.read().vars();
    // Keyed per view, so every switch mounts a fresh wrapper and its hooks stay stable.
    let view = *ui.view.read();
    let vkey = match view {
        View::Workspace => format!("ws-{}", dock::SPACES.read().current),
        View::Widget(id) => format!("w-{id}"),
        View::Settings => "settings".to_string(),
    };
    rsx! {
        style { ":root{{{vars}}}" }
        div { class: "app",
            TopBar {}
            div { class: "app-body",
                Rail {}
                div { class: "main",
                    crate::updates::UpdateBanner {}
                    div { class: "content",
                        for v in std::iter::once(view) {
                            div { key: "{vkey}", class: "view",
                                match v {
                                    View::Workspace => rsx! { dock::Dock {} },
                                    View::Widget(id) => rsx! { dock::Single { id } },
                                    View::Settings => rsx! { settings::Settings {} },
                                }
                            }
                        }
                    }
                }
            }
            dock::DockMenus {}
            if *ui.palette.read() { palette::Palette {} }
            if let Some(prefill) = ui.quick_add.read().clone() { quick_add::QuickAdd { prefill } }
            if let Some((ts, x, y, event)) = *ui.time_menu.read() { time_menu::TimeMenu { ts, x, y, event } }
            if let Some(t) = ui.toast.read().clone() {
                div {
                    key: "{t.id}",
                    class: if t.error { "toast error" } else if t.undo.is_some() { "toast with-action" } else { "toast" },
                    // Drop the toast (and its undo) once the fade-out finishes.
                    onanimationend: move |_| {
                        let mut toast = ui.toast;
                        if toast.peek().as_ref().is_some_and(|cur| cur.id == t.id) {
                            toast.set(None);
                        }
                    },
                    span { "{t.text}" }
                    if t.undo.is_some() {
                        button { class: "toast-btn", onclick: move |_| ui.undo(&store), "Undo" kbd { "Ctrl Z" } }
                    }
                }
            }
        }
    }
}

#[component]
fn Rail() -> Element {
    let ui = use_ui();
    let view = *ui.view.read();
    let docked: Vec<String> = dock::SPACES.read().cur().root.as_ref().map(|r| r.panels().into_iter().map(String::from).collect()).unwrap_or_default();
    rsx! {
        nav { class: "rail", "data-drag": "",
            for (i, w) in REGISTRY.iter().enumerate() {
                RailButton {
                    key: "{w.id}",
                    icon: w.icon,
                    title: w.title,
                    tip: format!("{}  Ctrl+{}", w.title, i + 1),
                    active: view == View::Widget(w.id),
                    docked: view == View::Workspace && docked.iter().any(|d| d == w.id),
                    to: View::Widget(w.id),
                    tab: w.id,
                }
            }
            div { class: "spacer" }
            RailButton { icon: icons::SETTINGS, title: "Settings", tip: "Settings  Ctrl+,", active: view == View::Settings, to: View::Settings }
        }
    }
}

#[component]
fn RailButton(
    icon: &'static str,
    title: &'static str,
    tip: String,
    active: bool,
    #[props(default)] docked: bool,
    to: View,
    #[props(default)] tab: Option<&'static str>,
) -> Element {
    let mut ui = use_ui();
    rsx! {
        button {
            class: if active { "rail-btn active" } else if docked { "rail-btn docked" } else { "rail-btn" },
            "data-tab": tab,
            "data-title": title,
            "aria-label": title,
            onclick: move |_| {
                let back = *ui.view.peek() == to;
                ui.view.set(if back { View::Workspace } else { to });
            },
            Icon { d: icon }
            span { class: "tip", "{tip}" }
        }
    }
}

#[component]
fn TopBar() -> Element {
    let store = use_store();
    let mut ui = use_ui();
    let date = ui.today.read().format("%a, %b %-d").to_string();
    rsx! {
        header { class: "topbar", "data-drag": "",
            dock::WorkspaceBar {}
            div { class: "grow" }
            span { class: "date", "{date}" }
            button { class: "search-btn", onclick: move |_| ui.palette.set(true),
                Icon { d: icons::SEARCH }
                span { "Search or create" }
                kbd { "Ctrl K" }
            }
            button { class: "dock-btn pop", title: "Pop out a small window  (Ctrl+M)", onclick: move |_| crate::mini::open(&store, ui), Icon { d: icons::POP_OUT } }
            WindowControls {}
        }
    }
}

/// Palette entries owned by the shell itself.
pub fn shell_commands() -> Vec<Command> {
    let mut v = vec![
        Command::new("Go to", icons::OVERVIEW, "Workspace", Action::Open(View::Workspace)).shortcut("Ctrl+0").keywords("home dashboard overview"),
        Command::new("Go to", icons::SETTINGS, "Settings", Action::Open(View::Settings)).shortcut("Ctrl+,").keywords("preferences"),
        Command::new("Create", icons::PLUS, "Quick add", Action::QuickAdd("")).shortcut("Ctrl+J"),
        Command::new("App", icons::POP_OUT, "Pop out a small window", Action::Run(crate::mini::open)).shortcut("Ctrl+M").keywords("mini float todo on top"),
        Command::new("App", icons::OVERVIEW, "Workspaces…", Action::Run(dock::open_menu)).keywords("layout panels switch new rename"),
        Command::new("App", icons::REFRESH, "Reset workspace layout", Action::Run(dock::reset)).keywords("panels restore"),
        Command::new("App", icons::SUN, "Toggle light / dark", Action::ToggleTheme).shortcut("Ctrl+Shift+L").keywords("theme mode"),
    ];
    v.extend(theme::preset_names().map(|(id, name)| Command::new("App", icons::SUN, format!("Theme: {name}"), Action::SetTheme(id)).keywords("color colour appearance gradient")));
    v.extend([
        Command::new("Data", icons::DOWNLOAD, "Export backup…", Action::Run(settings::export_backup)).keywords("save file"),
        Command::new("Data", icons::UPLOAD, "Restore from backup…", Action::Run(settings::restore_backup)).keywords("import load"),
        Command::new("Data", icons::PROJECTS, "Open data folder", Action::Run(settings::open_data_folder)).keywords("location explorer"),
        Command::new("Data", icons::TRASH, "Clear sample data…", Action::Run(settings::clear_sample)).keywords("seed demo remove"),
        Command::new("Data", icons::REFRESH, "Reload sample data…", Action::Run(settings::reload_sample)).keywords("seed demo"),
    ]);
    v
}

pub fn all_commands() -> Vec<Command> {
    let mut out = shell_commands();
    for w in REGISTRY {
        out.extend((w.commands)().into_iter().map(|mut c| {
            if let (Action::Open(View::Widget(id)), None) = (c.action, c.shortcut) {
                c.shortcut = shortcut_of(id);
            }
            c
        }));
    }
    out
}

/// Minimise / maximise / close, drawn by the app since the window has no Windows title bar.
#[component]
fn WindowControls() -> Element {
    let win = dioxus::desktop::use_window();
    let store = use_store();
    let mut maximized = use_signal(|| win.is_maximized());
    let w = win.clone();
    dioxus::desktop::use_wry_event_handler(move |event, _| {
        use dioxus::desktop::tao::event::{Event, WindowEvent};
        if let Event::WindowEvent { window_id, event: WindowEvent::Resized(_), .. } = event {
            if *window_id != w.id() {
                return;
            }
            let m = w.is_maximized();
            if *maximized.peek() != m {
                maximized.set(m);
            }
        }
    });
    let (w_min, w_max, w_close) = (win.clone(), win.clone(), win);
    rsx! {
        div { class: "win-controls",
            button { class: "win-btn", title: "Minimize", onclick: move |_| w_min.set_minimized(true), Icon { d: icons::WIN_MIN } }
            button { class: "win-btn", title: if maximized() { "Restore" } else { "Maximize" },
                onclick: move |_| w_max.set_maximized(!w_max.is_maximized()),
                Icon { d: if maximized() { icons::WIN_RESTORE } else { icons::WIN_MAX } }
            }
            button { class: "win-btn close", title: "Close", onclick: move |_| crate::window_state::close_app(&store, &w_close), Icon { d: icons::WIN_CLOSE } }
        }
    }
}
