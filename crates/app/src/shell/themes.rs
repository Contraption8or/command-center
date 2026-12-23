//! Settings → Appearance: pick a theme, or make one. Edits apply straight away.

use super::color::ColorField;
use crate::icons::{self, Icon};
use crate::state::{set_theme, use_ui};
use crate::store::use_store;
use crate::theme::{self, Theme, MAX_STOPS};
use dioxus::prelude::*;

#[component]
pub fn ThemePicker() -> Element {
    let store = use_store();
    let ui = use_ui();
    let current = ui.theme.read().clone();
    let mine = store.read(theme::custom);
    let (s_copy, from) = (store.clone(), current.clone());
    let copy = move |_| {
        if let Ok(t) = store_copy(&s_copy, &from) {
            set_theme(&s_copy, ui, &t.id);
        }
    };
    let (plain, grad): (Vec<_>, Vec<_>) = theme::presets().into_iter().partition(|t| t.gradient.is_empty());
    let mut groups = vec![("Solid", plain), ("Gradient", grad)];
    if !mine.is_empty() {
        groups.push(("Yours", mine));
    }
    rsx! {
        div { class: "panel",
            div { class: "panel-head",
                h3 { "Theme" }
                div { class: "grow" }
                button { class: "btn", onclick: copy, Icon { d: icons::PLUS } if current.is_custom() { "Duplicate theme" } else { "Customize {current.name}" } }
            }
            for (name, list) in groups {
                div { key: "{name}", class: "theme-group",
                    span { class: "pd-label", "{name}" }
                    div { class: "theme-grid",
                        for t in list { Tile { key: "{t.id}", on: t.id == current.id, theme: t } }
                    }
                }
            }
        }
        if current.is_custom() { Editor { key: "{current.id}", theme: current } }
    }
}

fn store_copy(store: &crate::store::Store, from: &Theme) -> anyhow::Result<Theme> {
    store.write(|db| theme::duplicate(db, from))
}

/// A theme shown as a tiny workspace in its own colours.
#[component]
fn Tile(theme: Theme, on: bool) -> Element {
    let store = use_store();
    let ui = use_ui();
    let id = theme.id.clone();
    rsx! {
        button { class: if on { "theme-tile on" } else { "theme-tile" }, "aria-pressed": "{on}", onclick: move |_| set_theme(&store, ui, &id),
            div { class: "theme-prev", style: "{theme.vars()}",
                div { i {} b {} b {} }
                div { i {} b {} em {} }
            }
            span { "{theme.name}" }
        }
    }
}

#[component]
fn Editor(theme: Theme) -> Element {
    let store = use_store();
    let ui = use_ui();
    let mut name = use_signal(|| theme.name.clone());
    let t = theme.clone();
    let s = store.clone();
    // Apply a change to the theme on screen and save it.
    let edit = use_callback(move |f: std::rc::Rc<dyn Fn(&mut Theme)>| {
        let mut sig = ui.theme;
        let mut next = sig.peek().clone();
        f(&mut next);
        let _ = s.write(|db| theme::store(db, &next));
        sig.set(next);
    });
    let s_del = store.clone();
    let gone = theme.clone();
    let remove = move |_| {
        let _ = s_del.write(|db| theme::delete(db, &gone.id));
        set_theme(&s_del, ui, "dark");
        let gone = gone.clone();
        ui.notify_undo(format!("Deleted theme “{}”", gone.name), move |s| {
            let _ = s.write(|db| theme::store(db, &gone));
            set_theme(s, ui, &gone.id);
        });
    };
    type Field = (&'static str, String, fn(&mut Theme) -> &mut String);
    let colors: [Field; 7] = [
        ("Background", t.bg.clone(), |t| &mut t.bg),
        ("Panels", t.panel.clone(), |t| &mut t.panel),
        ("Text", t.text.clone(), |t| &mut t.text),
        ("Accent", t.accent.clone(), |t| &mut t.accent),
        ("Done", t.good.clone(), |t| &mut t.good),
        ("Warning", t.warn.clone(), |t| &mut t.warn),
        ("Overdue", t.bad.clone(), |t| &mut t.bad),
    ];
    let low = theme::parse_hex(&t.panel).zip(theme::parse_hex(&t.text)).is_some_and(|(a, b)| theme::contrast(a, b) < 4.5);
    let n = t.gradient.len();
    rsx! {
        div { class: "panel theme-editor",
            div { class: "panel-head",
                h3 { "Edit theme" }
                div { class: "grow" }
                button { class: "btn danger", onclick: remove, "Delete theme" }
            }
            div { class: "row",
                span { class: "label", "Name" }
                div { class: "value",
                    input { class: "input", value: "{name}", spellcheck: "false",
                        oninput: move |e| {
                            let v = e.value();
                            name.set(v.clone());
                            if !v.trim().is_empty() { edit.call(std::rc::Rc::new(move |t| t.name = v.trim().to_string())); }
                        } }
                }
            }
            div { class: "row top",
                span { class: "label", "Colors" }
                div { class: "value",
                    div { class: "color-grid",
                        for (label, value, field) in colors {
                            ColorField { key: "{label}", label, value, onchange: move |c: String| edit.call(std::rc::Rc::new(move |t| *field(t) = c.clone())) }
                        }
                    }
                    if low { span { class: "chip warn", "Text is hard to read on these panels" } }
                }
            }
            div { class: "row top",
                span { class: "label", "Gradient" }
                div { class: "value",
                    div { class: "color-grid",
                        for (i, c) in t.gradient.iter().cloned().enumerate() {
                            div { key: "{i}", class: "stop",
                                ColorField { label: format!("Color {}", i + 1), value: c, onchange: move |c: String| edit.call(std::rc::Rc::new(move |t| if let Some(x) = t.gradient.get_mut(i) { *x = c.clone() })) }
                                button { class: "icon-btn", title: "Remove this color", onclick: move |_| edit.call(std::rc::Rc::new(move |t| { if i < t.gradient.len() { t.gradient.remove(i); } })), Icon { d: icons::CLOSE } }
                            }
                        }
                    }
                    if n < MAX_STOPS {
                        button { class: "btn", onclick: move |_| edit.call(std::rc::Rc::new(|t| {
                            // The first press gives a gradient to look at right away.
                            if t.gradient.is_empty() {
                                t.gradient = vec![t.accent.clone(), t.bg.clone()];
                                if t.strength == 0 { t.strength = 70; t.angle = 135; }
                            } else {
                                t.gradient.push(t.accent.clone());
                            }
                        })),
                            Icon { d: icons::PLUS } if n == 0 { "Add a gradient" } else { "Add color" } }
                    }
                }
            }
            if n > 0 {
                div { class: "row",
                    span { class: "label", "Strength" }
                    div { class: "value",
                        input { r#type: "range", class: "range", min: 0, max: 100, value: "{t.strength}", style: "--p: {t.strength}%", "aria-label": "Strength",
                            oninput: move |e| if let Ok(v) = e.value().parse::<u8>() { edit.call(std::rc::Rc::new(move |t| t.strength = v)); } }
                        span { class: "num", "{t.strength}%" }
                    }
                }
                if n > 1 {
                    div { class: "row",
                        span { class: "label", "Angle" }
                        div { class: "value",
                            input { r#type: "range", class: "range", min: 0, max: 360, step: 5, value: "{t.angle}", style: "--p: {t.angle as f64 / 3.6}%", "aria-label": "Angle",
                                oninput: move |e| if let Ok(v) = e.value().parse::<u16>() { edit.call(std::rc::Rc::new(move |t| t.angle = v)); } }
                            span { class: "num", "{t.angle}°" }
                        }
                    }
                }
            }
        }
    }
}
