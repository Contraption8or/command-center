//! The workspace: docked panels that can be dragged by their tab, split, stacked as tabs and
//! resized, plus the bar that switches between saved workspaces.
//!
//! Drop a panel on another panel's middle (or tab strip) to stack it there, on one of its edges
//! to split it, or on the edge of the window to run along that whole side. Icons in the side
//! rail can be dragged in the same way.

use super::layout::{self, dock_edge, dock_side, dock_tab, Node, Side, Workspace, Workspaces};
use crate::icons::{self, Icon};
use crate::panels::{self, PanelBody};
use crate::state::{use_ui, Ui, View};
use crate::store::{use_store, Store};
use dioxus::prelude::*;

pub static SPACES: GlobalSignal<Workspaces> = Signal::global(Workspaces::default);

/// Which menu is open: the workspace list, or a panel group's "add panel" list.
#[derive(Clone, PartialEq)]
enum Menu {
    None,
    Spaces,
    Add { group: String, x: f64, y: f64 },
}
static MENU: GlobalSignal<Menu> = Signal::global(|| Menu::None);
/// Workspace being renamed in the menu.
static RENAMING: GlobalSignal<Option<u32>> = Signal::global(|| None);

/// Load the saved workspaces (on start, and after restoring a backup).
pub fn load(store: &Store) {
    let w = store.peek(Workspaces::load);
    *SPACES.write() = w;
}

/// Change the workspaces and save them.
fn edit(store: &Store, f: impl FnOnce(&mut Workspaces)) {
    f(&mut SPACES.write());
    layout::save(store, &SPACES.peek());
}

/// Bring a docked panel's tab forward. False if the current workspace doesn't have it.
pub fn focus(id: &str) -> bool {
    if !SPACES.peek().cur().root.as_ref().is_some_and(|r| r.has(id)) {
        return false;
    }
    if let Some(r) = SPACES.write().cur_mut().root.as_mut() {
        r.activate(id);
    }
    true
}

pub fn switch(store: &Store, mut ui: Ui, id: u32) {
    edit(store, |w| w.current = id);
    ui.view.set(View::Workspace);
}

/// Alt+1…9.
pub fn switch_nth(store: &Store, ui: Ui, n: usize) {
    let id = SPACES.peek().list.get(n).map(|s| s.id);
    if let Some(id) = id {
        switch(store, ui, id);
    }
}

pub fn close_menu() -> bool {
    let open = *MENU.peek() != Menu::None;
    if open {
        *MENU.write() = Menu::None;
        *RENAMING.write() = None;
    }
    open
}

pub fn open_menu(_: &Store, _: Ui) {
    *MENU.write() = Menu::Spaces;
}

/// Back to the layout this workspace was last saved with.
pub fn reset(store: &Store, mut ui: Ui) {
    let old = SPACES.peek().cur().root.clone();
    let id = SPACES.peek().current;
    edit(store, |w| {
        let s = w.cur_mut();
        s.root = s.saved.clone();
    });
    ui.view.set(View::Workspace);
    ui.notify_undo("Layout reset", move |s| {
        let old = old.clone();
        edit(s, |w| {
            if let Some(x) = w.list.iter_mut().find(|x| x.id == id) {
                x.root = old;
            }
        });
    });
}

const DOCK_JS: &str = r#"
const send = (m) => dioxus.send(m);
if (!window.__ccDock) {
  window.__ccDock = true;
  const track = (mv, up) => {
    const end = (e) => {
      document.removeEventListener('mousemove', mv, true);
      document.removeEventListener('mouseup', end, true);
      up(e);
    };
    document.addEventListener('mousemove', mv, true);
    document.addEventListener('mouseup', end, true);
  };
  document.addEventListener('mousedown', (e) => {
    if (e.button !== 0) return;

    // Divider: resize live, report the final share.
    const gut = e.target.closest('.dock-gutter');
    if (gut) {
      e.preventDefault();
      const split = gut.parentElement, r = split.getBoundingClientRect(), row = split.classList.contains("lr");
      let ratio = null;
      document.body.classList.add(row ? 'sizing-x' : 'sizing-y');
      gut.classList.add('on');
      track((ev) => {
        const size = row ? r.width : r.height, pos = row ? ev.clientX - r.left : ev.clientY - r.top;
        const min = Math.min(.4, (row ? 170 : 70) / size);
        ratio = Math.min(1 - min, Math.max(min, pos / size));
        split.style.setProperty('--ratio', ratio);
      }, () => {
        document.body.classList.remove('sizing-x', 'sizing-y');
        gut.classList.remove('on');
        if (ratio !== null) send('ratio|' + split.dataset.path + '|' + ratio.toFixed(4));
      });
      return;
    }

    // Drag a tab or a rail icon.
    const grab = e.target.closest('.dtab[data-panel], .rail-btn[data-tab]');
    if (!grab || e.target.closest('.dtab-x')) return;
    const id = grab.dataset.panel || grab.dataset.tab, sx = e.clientX, sy = e.clientY;
    let ghost = null, zone = null, drop = null;

    const find = (x, y) => {
      const el = document.elementFromPoint(x, y);
      if (!el) return null;
      const box = (l, t, w, h) => ({ l, t, w, h });
      const icon = el.closest('.rail-btn[data-tab]');
      if (icon) {
        if (icon.dataset.tab === id || grab.dataset.panel) return null;
        const r = icon.getBoundingClientRect();
        return { msg: 'pair|' + id + '|' + icon.dataset.tab, box: box(r.left, r.top, r.width, r.height) };
      }
      const root = document.querySelector('.dock-root');
      if (!root) {
        const c = el.closest('.single');
        if (!c || c.dataset.single === id) return null;
        const r = c.getBoundingClientRect(), left = x < r.left + r.width / 2;
        return { msg: 'pair|' + (left ? c.dataset.single + '|' + id : id + '|' + c.dataset.single), box: box(left ? r.left : r.left + r.width / 2, r.top, r.width / 2, r.height) };
      }
      const R = root.getBoundingClientRect();
      if (x < R.left || x > R.right || y < R.top || y > R.bottom) return null;
      if (!root.querySelector('.dock-group')) return { msg: 'edge|' + id + '|left', box: box(R.left, R.top, R.width, R.height) };
      const E = 14;
      if (x < R.left + E) return { msg: 'edge|' + id + '|left', box: box(R.left, R.top, R.width * .28, R.height) };
      if (x > R.right - E) return { msg: 'edge|' + id + '|right', box: box(R.left + R.width * .72, R.top, R.width * .28, R.height) };
      if (y > R.bottom - E) return { msg: 'edge|' + id + '|bottom', box: box(R.left, R.top + R.height * .72, R.width, R.height * .28) };
      const g = el.closest('.dock-group');
      if (!g) return null;
      const t = g.dataset.group, r = g.getBoundingClientRect(), strip = g.querySelector('.dock-tabs').getBoundingClientRect();
      if (y < strip.bottom) {
        const tabs = [...g.querySelectorAll('.dtab')];
        const next = tabs.find((b) => { const q = b.getBoundingClientRect(); return x < q.left + q.width / 2; });
        const at = next ? next.getBoundingClientRect().left : tabs[tabs.length - 1].getBoundingClientRect().right;
        if (next && next.dataset.panel === id) {
          const after = tabs[tabs.indexOf(next) + 1];
          return { msg: 'tab|' + id + '|' + t + '|' + (after ? after.dataset.panel : ''), box: box(at - 1, strip.top, 3, strip.height) };
        }
        return { msg: 'tab|' + id + '|' + t + '|' + (next ? next.dataset.panel : ''), box: box(at - 1, strip.top, 3, strip.height) };
      }
      const fx = (x - r.left) / r.width, fy = (y - strip.bottom) / (r.bottom - strip.bottom);
      const d = { left: fx, right: 1 - fx, top: fy, bottom: 1 - fy };
      const side = Object.keys(d).sort((a, b) => d[a] - d[b])[0];
      if (d[side] > .28) return { msg: 'tab|' + id + '|' + t + '|', box: box(r.left, r.top, r.width, r.height) };
      const half = { left: [r.left, r.top, r.width / 2, r.height], right: [r.left + r.width / 2, r.top, r.width / 2, r.height],
        top: [r.left, r.top, r.width, r.height / 2], bottom: [r.left, r.top + r.height / 2, r.width, r.height / 2] }[side];
      return { msg: 'side|' + id + '|' + t + '|' + side, box: box(...half) };
    };

    const clear = () => {
      if (ghost) ghost.remove();
      if (zone) zone.remove();
      grab.classList.remove('drag-src');
      document.body.classList.remove('panel-dragging');
      document.removeEventListener('keydown', esc, true);
    };
    let dead = false;
    const esc = (k) => { if (k.key === 'Escape') { k.stopPropagation(); dead = true; drop = null; clear(); } };
    track((ev) => {
      if (dead) return;
      if (!ghost) {
        if (Math.hypot(ev.clientX - sx, ev.clientY - sy) < 6) return;
        ghost = document.createElement('div');
        ghost.className = 'dock-ghost';
        ghost.textContent = grab.dataset.title;
        zone = document.createElement('div');
        zone.className = 'dock-zone';
        document.body.append(zone, ghost);
        document.body.classList.add('panel-dragging');
        grab.classList.add('drag-src');
        document.addEventListener('keydown', esc, true);
      }
      ghost.style.transform = `translate(${ev.clientX + 12}px, ${ev.clientY + 10}px)`;
      drop = find(ev.clientX, ev.clientY);
      zone.style.display = drop ? 'block' : 'none';
      if (drop) Object.assign(zone.style, { left: drop.box.l + 'px', top: drop.box.t + 'px', width: drop.box.w + 'px', height: drop.box.h + 'px' });
    }, () => {
      if (!ghost) return; // a plain click
      if (!dead) clear();
      if (drop) send(drop.msg);
      // The drag ends in a click on whatever is under the pointer: swallow it.
      const kill = (c) => { c.stopPropagation(); c.preventDefault(); };
      document.addEventListener('click', kill, { capture: true, once: true });
      setTimeout(() => document.removeEventListener('click', kill, true), 60);
    });
  }, true);
}
await new Promise(() => {});
"#;

/// Runs the drag script for the app's lifetime.
pub fn use_dock_bridge() {
    let store = use_store();
    let ui = use_ui();
    use_hook(|| load(&store));
    use_future(move || {
        let store = store.clone();
        async move {
            let mut bridge = document::eval(DOCK_JS);
            while let Ok(msg) = bridge.recv::<String>().await {
                handle(&store, ui, &msg);
            }
        }
    });
}

fn handle(store: &Store, ui: Ui, msg: &str) {
    let p: Vec<&str> = msg.split('|').collect();
    let known = |id: &str| panels::get(id).is_some();
    match p.as_slice() {
        ["ratio", path, r] => {
            if let Ok(r) = r.parse() {
                edit(store, |w| {
                    if let Some(root) = w.cur_mut().root.as_mut() {
                        root.set_ratio(path, r);
                    }
                });
            }
        }
        ["tab", id, target, before] if known(id) => edit(store, |w| {
            dock_tab(&mut w.cur_mut().root, id, target, (!before.is_empty()).then_some(*before));
        }),
        ["side", id, target, side] if known(id) => {
            if let Some(side) = Side::parse(side) {
                edit(store, |w| {
                    dock_side(&mut w.cur_mut().root, id, target, side);
                });
            }
        }
        ["edge", id, side] if known(id) => {
            if let Some(side) = Side::parse(side) {
                edit(store, |w| {
                    dock_edge(&mut w.cur_mut().root, id, side);
                });
            }
        }
        // An icon dropped on another icon, or on a panel that fills the window: a workspace
        // with just those two (reused if there already is one).
        ["pair", right, left] => pair(store, ui, left, right),
        _ => {}
    }
}

fn pair(store: &Store, mut ui: Ui, left: &str, right: &str) {
    let (Some(l), Some(r)) = (panels::get(left), panels::get(right)) else { return };
    let name = format!("{} + {}", l.title, r.title);
    edit(store, |w| match w.list.iter().find(|s| s.name == name).map(|s| s.id) {
        Some(id) => w.current = id,
        None => w.add(&name, Some(layout::row(0.5, layout::group(&[l.id]), layout::group(&[r.id])))),
    });
    ui.view.set(View::Workspace);
}

/// The docked panels of the current workspace.
#[component]
pub fn Dock() -> Element {
    let root = SPACES.read().cur().root.clone();
    rsx! {
        div { class: "dock-root",
            match root {
                Some(node) => rsx! { DockNode { node, path: String::new() } },
                None => rsx! {
                    div { class: "dock-empty",
                        button { class: "btn", onclick: move |e| { let p = e.client_coordinates(); *MENU.write() = Menu::Add { group: String::new(), x: p.x, y: p.y }; },
                            Icon { d: icons::PLUS } "Add panel" }
                    }
                },
            }
        }
    }
}

#[component]
fn DockNode(node: Node, path: String) -> Element {
    match node {
        Node::Split { row, ratio, a, b } => rsx! {
            div { class: if row { "dock-split lr" } else { "dock-split tb" }, style: "--ratio: {ratio}", "data-path": "{path}",
                div { class: "dock-side a", DockNode { node: *a, path: format!("{path}a") } }
                div { class: "dock-gutter" }
                div { class: "dock-side b", DockNode { node: *b, path: format!("{path}b") } }
            }
        },
        Node::Group { tabs, active } => rsx! { DockGroup { tabs, active } },
    }
}

#[component]
fn DockGroup(tabs: Vec<String>, active: String) -> Element {
    let store = use_store();
    let mut ui = use_ui();
    let shown = panels::get(&active);
    let group = active.clone();
    rsx! {
        // Focusable, so clicking anywhere in a panel outlines it.
        section { class: "dock-group", "data-group": "{active}", tabindex: -1,
            div { class: "dock-tabs",
                for p in tabs.iter().filter_map(|t| panels::get(t)) {
                    {
                        let (s_on, s_x) = (store.clone(), store.clone());
                        rsx! {
                            div {
                                key: "{p.id}",
                                class: if p.id == active { "dtab on" } else { "dtab" },
                                "data-panel": p.id,
                                "data-title": p.title,
                                onclick: move |_| edit(&s_on, |w| { if let Some(r) = w.cur_mut().root.as_mut() { r.activate(p.id); } }),
                                ondoubleclick: move |_| ui.view.set(View::Widget(p.id)),
                                span { "{p.title}" }
                                button { class: "dtab-x", tabindex: -1, title: "Close panel",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        edit(&s_x, |w| { let s = w.cur_mut(); s.root = s.root.take().and_then(|r| r.without(p.id)); });
                                    },
                                    Icon { d: icons::CLOSE }
                                }
                            }
                        }
                    }
                }
                button { class: "dock-btn", title: "Add panel",
                    onclick: move |e| { let p = e.client_coordinates(); *MENU.write() = Menu::Add { group: group.clone(), x: p.x, y: p.y }; },
                    Icon { d: icons::PLUS }
                }
                div { class: "grow" }
                if let Some(p) = shown {
                    button { class: "dock-btn", title: "Maximize panel", onclick: move |_| ui.view.set(View::Widget(p.id)), Icon { d: icons::EXPAND } }
                }
            }
            if let Some(p) = shown {
                div { class: "dock-body", key: "{p.id}", PanelBody { id: p.id } }
            }
        }
    }
}

/// One panel filling the window.
#[component]
pub fn Single(id: &'static str) -> Element {
    let mut ui = use_ui();
    let Some(p) = panels::get(id) else { return rsx! {} };
    rsx! {
        section { class: "dock-group single", "data-single": id, tabindex: -1,
            div { class: "dock-tabs", ondoubleclick: move |_| ui.view.set(View::Workspace),
                div { class: "dtab on", span { "{p.title}" } }
                div { class: "grow" }
                button { class: "dock-btn", title: "Back to workspace  (Esc)", onclick: move |_| ui.view.set(View::Workspace), Icon { d: icons::WIN_RESTORE } }
            }
            div { class: "dock-body", PanelBody { id } }
        }
    }
}

/// Workspace tabs and the Workspaces button, in the top bar.
#[component]
pub fn WorkspaceBar() -> Element {
    let store = use_store();
    let ui = use_ui();
    let w = SPACES.read().clone();
    let on = *ui.view.read() == View::Workspace;
    let open = *MENU.read() == Menu::Spaces;
    rsx! {
        div { class: "ws-bar",
            button { class: if open { "ws-btn on" } else { "ws-btn" }, title: "Workspaces",
                onclick: move |_| *MENU.write() = if open { Menu::None } else { Menu::Spaces },
                Icon { d: icons::OVERVIEW }
                span { "Workspaces" }
                Icon { d: icons::CHEVRON }
            }
            for (i, s) in w.list.into_iter().enumerate() {
                {
                    let st = store.clone();
                    rsx! {
                        button { key: "{s.id}", class: if on && s.id == w.current { "ws-tab on" } else { "ws-tab" }, title: "{s.name}  (Alt+{i + 1})",
                            onclick: move |_| switch(&st, ui, s.id), "{s.name}" }
                    }
                }
            }
        }
    }
}

/// The open menu, if any.
#[component]
pub fn DockMenus() -> Element {
    let store = use_store();
    let ui = use_ui();
    let menu = MENU.read().clone();
    let (s_new, s_dup, s_save, s_reset) = (store.clone(), store.clone(), store.clone(), store.clone());
    let mut name = use_signal(String::new);
    let mut create = move || {
        let n = name.peek().trim().to_string();
        if !n.is_empty() {
            name.set(String::new());
            // Starts as a copy of what's on screen.
            edit(&s_new, |w| { let root = w.cur().root.clone(); w.add(&n, root) });
            let mut ui = ui;
            ui.view.set(View::Workspace);
            close_menu();
        }
    };
    let mut create2 = create.clone();
    match menu {
        Menu::None => rsx! {},
        Menu::Spaces => {
            let w = SPACES.read().clone();
            let (n, changed) = (w.list.len(), w.cur().root != w.cur().saved);
            rsx! {
                div { class: "menu-scrim", onclick: move |_| { close_menu(); },
                    div { class: "ws-menu", onclick: move |e| e.stop_propagation(),
                        for (i, s) in w.list.iter().cloned().enumerate() {
                            SpaceRow { key: "{s.id}", space: s.clone(), current: s.id == w.current, first: i == 0, last: i + 1 == n }
                        }
                        div { class: "tm-sep" }
                        div { class: "ws-new",
                            input { class: "input", placeholder: "New workspace name", spellcheck: "false", value: "{name}",
                                oninput: move |e| name.set(e.value()),
                                onkeydown: move |e| if e.key() == Key::Enter { create(); } }
                            button { class: "btn", disabled: name.read().trim().is_empty(), onclick: move |_| create2(), "Create" }
                        }
                        div { class: "tm-sep" }
                        div { class: "ws-acts",
                            button { class: "btn", disabled: !changed, onclick: move |_| { edit(&s_save, |w| { let s = w.cur_mut(); s.saved = s.root.clone(); }); close_menu(); ui.notify("Layout saved"); }, "Save layout" }
                            button { class: "btn", disabled: !changed, onclick: move |_| { close_menu(); reset(&s_reset, ui); }, "Reset layout" }
                            button { class: "btn", onclick: move |_| { edit(&s_dup, |w| { let c = w.cur().clone(); w.add(&c.name, c.root); }); }, "Duplicate" }
                        }
                    }
                }
            }
        }
        Menu::Add { group, x, y } => {
            let root = SPACES.read().cur().root.clone();
            let free: Vec<_> = panels::all().filter(|p| !root.as_ref().is_some_and(|r| r.has(p.id))).collect();
            let tall = free.len() * 28 + 20;
            rsx! {
                div { class: "menu-scrim", onclick: move |_| { close_menu(); },
                    div { class: "add-menu", style: "left: min({x}px, calc(100vw - 210px)); top: min({y}px, calc(100vh - {tall}px));", onclick: move |e| e.stop_propagation(),
                        if free.is_empty() { div { class: "tm-head", "Every panel is open" } }
                        for p in free {
                            {
                                let (st, group) = (store.clone(), group.clone());
                                rsx! {
                                    button { key: "{p.id}", class: "menu-item",
                                        onclick: move |_| {
                                            edit(&st, |w| {
                                                let root = &mut w.cur_mut().root;
                                                if !dock_tab(root, p.id, &group, None) { dock_edge(root, p.id, Side::Left); }
                                            });
                                            close_menu();
                                        },
                                        Icon { d: p.icon } span { "{p.title}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SpaceRow(space: Workspace, current: bool, first: bool, last: bool) -> Element {
    let store = use_store();
    let ui = use_ui();
    let id = space.id;
    let mut name = use_signal(|| space.name.clone());
    let (s_go, s_up, s_down, s_del, s_name) = (store.clone(), store.clone(), store.clone(), store.clone(), store.clone());
    let rename = move || {
        let n = name.peek().trim().to_string();
        if !n.is_empty() {
            edit(&s_name, |w| {
                if let Some(s) = w.list.iter_mut().find(|s| s.id == id) {
                    s.name = n;
                }
            });
        }
        *RENAMING.write() = None;
    };
    let rename2 = rename.clone();
    let old_name = space.name.clone();
    rsx! {
        div { class: if current { "ws-row on" } else { "ws-row" },
            if RENAMING() == Some(id) {
                input { class: "input", value: "{name}", spellcheck: "false", "data-esc-local": "",
                    onmounted: move |e| async move { let _ = e.set_focus(true).await; document::eval("document.activeElement?.select?.()"); },
                    oninput: move |e| name.set(e.value()),
                    onblur: move |_| rename2(),
                    onkeydown: move |e| match e.key() { Key::Enter => rename(), Key::Escape => { name.set(old_name.clone()); *RENAMING.write() = None; } _ => {} } }
            } else {
                button { class: "ws-name", onclick: move |_| { switch(&s_go, ui, id); close_menu(); },
                    span { class: "ws-check", if current { Icon { d: icons::CHECK } } }
                    "{space.name}"
                }
                button { class: "icon-btn", title: "Move up", disabled: first, onclick: move |_| edit(&s_up, |w| w.shift(id, -1)), Icon { d: icons::ARROW_UP } }
                button { class: "icon-btn", title: "Move down", disabled: last, onclick: move |_| edit(&s_down, |w| w.shift(id, 1)), Icon { d: icons::ARROW_DOWN } }
                button { class: "icon-btn", title: "Rename", onclick: move |_| *RENAMING.write() = Some(id), Icon { d: icons::PENCIL } }
                button { class: "icon-btn", title: "Delete", disabled: first && last,
                    onclick: move |_| {
                        let old = SPACES.peek().clone();
                        edit(&s_del, |w| { w.remove(id); });
                        ui.notify_undo(format!("Deleted workspace “{}”", space.name), move |s| { let old = old.clone(); edit(s, |w| *w = old); });
                    },
                    Icon { d: icons::TRASH }
                }
            }
        }
    }
}
