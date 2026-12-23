//! Colour field: a swatch that opens a picker, beside a box for the hex value.

use crate::theme::{from_hsv, hex, parse_hex, to_hsv};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

const W: f64 = 212.0;
const H: f64 = 132.0;
const QUICK: [&str; 16] = [
    "#ffffff", "#c8ccd4", "#8a8f99", "#4a4d55", "#1d1e21", "#000000", "#e5646a", "#f0835f", "#d9a441", "#45b87c", "#3fc79a", "#4fb0c9", "#4a8df6", "#7d8cf8",
    "#a86be0", "#ea6b98",
];

#[component]
pub fn ColorField(label: String, value: String, onchange: EventHandler<String>) -> Element {
    let mut open = use_signal(|| None::<(f64, f64)>);
    // Kept as HSV while picking, so dragging through grey or black doesn't lose the hue.
    let mut hsv = use_signal(|| (0.0, 0.0, 0.0));
    let mut draft = use_signal(|| None::<String>);
    let shown = draft().unwrap_or_else(|| value.clone());
    let valid = parse_hex(&shown).is_some();
    let (h, s, v) = hsv();
    let mut set = move |c: (f64, f64, f64)| {
        hsv.set(c);
        onchange.call(hex(from_hsv(c.0, c.1, c.2)));
    };
    let mut at_square = move |e: &MouseEvent| {
        let p = e.element_coordinates();
        let hue = hsv.peek().0; // released before `set` writes it
        set((hue, (p.x / W).clamp(0.0, 1.0), 1.0 - (p.y / H).clamp(0.0, 1.0)));
    };
    let mut at_hue = move |e: &MouseEvent| {
        let (_, s, v) = *hsv.peek();
        set(((e.element_coordinates().x / W).clamp(0.0, 0.999) * 360.0, s, v));
    };
    let held = |e: &MouseEvent| e.held_buttons().contains(MouseButton::Primary);
    let start = value.clone();
    rsx! {
        div { class: "color-field",
            if !label.is_empty() { span { class: "pd-label", "{label}" } }
            div { class: "color-row",
                button { class: "color-swatch", style: "background: {value}", title: "Pick a color",
                    onclick: move |e| {
                        let p = e.client_coordinates();
                        hsv.set(to_hsv(parse_hex(&start).unwrap_or_default()));
                        open.set(Some((p.x, p.y)));
                    },
                }
                input { class: if valid { "input mono" } else { "input mono bad" }, value: "{shown}", spellcheck: "false", maxlength: 7, "aria-label": "{label} hex",
                    oninput: move |e| {
                        let t = e.value();
                        if let Some(c) = parse_hex(&t).filter(|_| t.trim().trim_start_matches('#').len() == 6) { onchange.call(hex(c)); }
                        draft.set(Some(t));
                    },
                    onblur: move |_| draft.set(None),
                }
            }
        }
        if let Some((x, y)) = open() {
            div { class: "dp-scrim", onclick: move |_| open.set(None),
                div { class: "dp-pop color-pop", style: "left: max(8px, min({x - 20.0}px, calc(100vw - 244px))); top: max(8px, min({y + 16.0}px, calc(100vh - 250px)));",
                    onclick: move |e| e.stop_propagation(),
                    div { class: "cp-square", style: "width: {W}px; height: {H}px; background-color: hsl({h}, 100%, 50%)",
                        onmousedown: move |e| at_square(&e),
                        onmousemove: move |e| if held(&e) { at_square(&e) },
                        i { style: "left: {s * W}px; top: {(1.0 - v) * H}px" }
                    }
                    div { class: "cp-hue", style: "width: {W}px",
                        onmousedown: move |e| at_hue(&e),
                        onmousemove: move |e| if held(&e) { at_hue(&e) },
                        i { style: "left: {h / 360.0 * W}px" }
                    }
                    div { class: "cp-quick",
                        for c in QUICK { button { key: "{c}", style: "background: {c}", title: "{c}", onclick: move |_| set(to_hsv(parse_hex(c).unwrap_or_default())) } }
                    }
                }
            }
        }
    }
}
