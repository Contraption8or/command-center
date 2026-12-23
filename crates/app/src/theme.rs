//! Themes. A theme is a handful of colours plus an optional gradient; every other colour the
//! app uses (borders, muted text, fields, hover fills…) is worked out from those, so a theme
//! made in Settings looks as finished as the built-in ones.

use cc_core::Db;
use serde::{Deserialize, Serialize};

const CURRENT_KEY: &str = "theme";
const CUSTOM_KEY: &str = "themes.custom";
/// Most colour stops a gradient can have.
pub const MAX_STOPS: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub bg: String,
    pub panel: String,
    pub text: String,
    pub accent: String,
    pub good: String,
    pub warn: String,
    pub bad: String,
    /// Colour stops behind the panels (empty = plain background).
    #[serde(default)]
    pub gradient: Vec<String>,
    #[serde(default)]
    pub angle: u16,
    /// How strongly the gradient shows, 0–100.
    #[serde(default)]
    pub strength: u8,
}

pub type Rgb = (u8, u8, u8);

/// `#rgb` or `#rrggbb` (the `#` is optional).
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#');
    if !h.is_ascii() {
        return None;
    }
    let h = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(&h, 16).ok()?;
    Some(((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

pub fn hex((r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn rgb(s: &str) -> Rgb {
    parse_hex(s).unwrap_or((128, 128, 128))
}

/// `a` moved `t` (0–1) of the way to `b`.
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn rgba(c: Rgb, a: f64) -> String {
    format!("rgba({}, {}, {}, {a})", c.0, c.1, c.2)
}

fn luminance(c: Rgb) -> f64 {
    let f = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
}

pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Black or white, whichever reads better on `c`.
fn ink_on(c: Rgb) -> &'static str {
    if contrast(c, (255, 255, 255)) >= 3.0 { "#ffffff" } else { "#111214" }
}

pub fn to_hsv((r, g, b): Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

pub fn from_hsv(h: f64, s: f64, v: f64) -> Rgb {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as u8 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let f = |n: f64| ((n + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (f(r), f(g), f(b))
}

struct Preset {
    id: &'static str,
    name: &'static str,
    /// bg, panel, text, accent, good, warn, bad
    c: [&'static str; 7],
    stops: &'static [&'static str],
    angle: u16,
    strength: u8,
}

const DARK: [&str; 3] = ["#45b87c", "#d9a441", "#e5646a"];

const PRESETS: [Preset; 11] = [
    Preset { id: "dark", name: "Dark", c: ["#121315", "#1d1e21", "#e2e3e6", "#4a8df6", DARK[0], DARK[1], DARK[2]], stops: &[], angle: 0, strength: 0 },
    Preset { id: "light", name: "Light", c: ["#d9dce1", "#f7f8fa", "#1a1d22", "#2563d6", "#15803d", "#b45309", "#c8323a"], stops: &[], angle: 0, strength: 0 },
    Preset { id: "plum", name: "Plum", c: ["#1a0f13", "#2c1b23", "#f3e8ec", "#c98a9b", "#9fb39a", "#d9b27c", "#e07a86"], stops: &[], angle: 0, strength: 0 },
    Preset { id: "black", name: "Black", c: ["#000000", "#0d0d0e", "#e6e6e8", "#4a8df6", DARK[0], DARK[1], DARK[2]], stops: &[], angle: 0, strength: 0 },
    Preset { id: "slate", name: "Slate", c: ["#10161d", "#1a232d", "#dde6ee", "#4fb0c9", DARK[0], DARK[1], DARK[2]], stops: &[], angle: 0, strength: 0 },
    Preset { id: "midnight", name: "Midnight", c: ["#090b1a", "#12152b", "#e4e7f7", "#7d8cf8", DARK[0], DARK[1], DARK[2]], stops: &["#14205c", "#3a1f73", "#0d3a66"], angle: 135, strength: 80 },
    Preset { id: "aurora", name: "Aurora", c: ["#07140f", "#0f1f1c", "#e2f1ea", "#3fc79a", "#5cc98a", DARK[1], DARK[2]], stops: &["#0a4a48", "#1c7a55", "#2b3f8a"], angle: 150, strength: 75 },
    Preset { id: "sunset", name: "Sunset", c: ["#170b14", "#241420", "#f7e8ea", "#f0835f", DARK[0], "#e0b050", "#ea6272"], stops: &["#4c1d5e", "#a3324f", "#c9693a"], angle: 160, strength: 75 },
    Preset { id: "ocean", name: "Ocean", c: ["#06121c", "#0e1f2c", "#dfeef7", "#3ea8e5", DARK[0], DARK[1], DARK[2]], stops: &["#0b3a5e", "#0e6a80", "#16324f"], angle: 180, strength: 80 },
    Preset { id: "cherry", name: "Cherry", c: ["#16080f", "#231019", "#f8e6ed", "#ea6b98", DARK[0], DARK[1], "#ef6a5c"], stops: &["#6b1540", "#3a1a5c"], angle: 135, strength: 80 },
    Preset { id: "dawn", name: "Dawn", c: ["#e9e4ec", "#fbfafc", "#231d2a", "#8a4fc4", "#15803d", "#b45309", "#c8323a"], stops: &["#f7c9b8", "#e3bfe6", "#b9cdf3"], angle: 135, strength: 85 },
];

fn build(p: &Preset) -> Theme {
    let [bg, panel, text, accent, good, warn, bad] = p.c.map(String::from);
    Theme {
        id: p.id.into(),
        name: p.name.into(),
        bg,
        panel,
        text,
        accent,
        good,
        warn,
        bad,
        gradient: p.stops.iter().map(|s| s.to_string()).collect(),
        angle: p.angle,
        strength: p.strength,
    }
}

pub fn presets() -> Vec<Theme> {
    PRESETS.iter().map(build).collect()
}

/// Ids and names of the built-in themes, for the command palette.
pub fn preset_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    PRESETS.iter().map(|p| (p.id, p.name))
}

pub fn custom(db: &Db) -> Vec<Theme> {
    db.setting(CUSTOM_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save_custom(db: &Db, list: &[Theme]) -> anyhow::Result<()> {
    db.set_setting(CUSTOM_KEY, &serde_json::to_string(list)?)
}

pub fn find(db: &Db, id: &str) -> Option<Theme> {
    custom(db).into_iter().chain(presets()).find(|t| t.id == id)
}

/// The theme in use (Dark if the saved one is gone).
pub fn current(db: &Db) -> Theme {
    db.setting(CURRENT_KEY).and_then(|id| find(db, &id)).unwrap_or_else(|| build(&PRESETS[0]))
}

pub fn select(db: &Db, id: &str) -> anyhow::Result<()> {
    db.set_setting(CURRENT_KEY, id)
}

/// Copy `from` into a new editable theme and return it.
pub fn duplicate(db: &Db, from: &Theme) -> anyhow::Result<Theme> {
    let mut list = custom(db);
    let n = list.iter().filter_map(|t| t.id.strip_prefix("custom-")?.parse::<u32>().ok()).max().unwrap_or(0) + 1;
    let taken = |name: &str| list.iter().any(|t| t.name == name);
    let base = format!("{} copy", from.name.trim_end_matches(" copy"));
    let name = if taken(&base) { (2..).map(|i| format!("{base} {i}")).find(|n| !taken(n)).unwrap_or(base) } else { base };
    let t = Theme { id: format!("custom-{n}"), name, ..from.clone() };
    list.push(t.clone());
    save_custom(db, &list)?;
    Ok(t)
}

/// Save an edited custom theme (or bring back a deleted one).
pub fn store(db: &Db, t: &Theme) -> anyhow::Result<()> {
    let mut list = custom(db);
    match list.iter_mut().find(|x| x.id == t.id) {
        Some(x) => *x = t.clone(),
        None => list.push(t.clone()),
    }
    save_custom(db, &list)
}

pub fn delete(db: &Db, id: &str) -> anyhow::Result<()> {
    let mut list = custom(db);
    list.retain(|t| t.id != id);
    save_custom(db, &list)
}

impl Theme {
    pub fn is_custom(&self) -> bool {
        self.id.starts_with("custom-")
    }
    pub fn is_dark(&self) -> bool {
        luminance(rgb(&self.panel)) < luminance(rgb(&self.text))
    }
    /// Window background, painted before the page loads so there is no flash.
    pub fn bg_rgb(&self) -> Rgb {
        rgb(&self.bg)
    }
    pub fn text_rgb(&self) -> Rgb {
        rgb(&self.text)
    }

    /// What sits behind the panels: the gradient, or the plain background.
    pub fn canvas(&self) -> String {
        let bg = rgb(&self.bg);
        let t = self.strength.min(100) as f64 / 100.0;
        let stops: Vec<String> = self.gradient.iter().map(|s| hex(mix(bg, rgb(s), t))).collect();
        match stops.as_slice() {
            [] => hex(bg),
            [one] => one.clone(),
            _ => format!("linear-gradient({}deg, {})", self.angle, stops.join(", ")),
        }
    }

    /// Every colour token, as CSS declarations.
    pub fn vars(&self) -> String {
        let (bg, panel, text, accent) = (rgb(&self.bg), rgb(&self.panel), rgb(&self.text), rgb(&self.accent));
        let dark = self.is_dark();
        let over = |t: f64| hex(mix(panel, text, t));
        // Over a gradient the panels let some of it through; menus stay solid.
        let (surface, s2, s3, border, strong, field, head) = if self.gradient.is_empty() {
            (hex(panel), over(0.045), over(0.10), over(0.12), over(0.22), if dark { hex(mix(panel, bg, 0.62)) } else { hex(mix(panel, (255, 255, 255), 0.9)) }, hex(mix(panel, bg, 0.42)))
        } else {
            let a = if dark { 0.74 } else { 0.78 };
            (rgba(panel, a), rgba(text, 0.05), rgba(text, 0.11), rgba(text, 0.13), rgba(text, 0.24), if dark { rgba(bg, 0.42) } else { rgba((255, 255, 255), 0.7) }, rgba(bg, 0.38))
        };
        let mut v: Vec<(&str, String)> = vec![
            ("bg", hex(bg)),
            ("canvas", self.canvas()),
            ("surface", surface),
            ("surface-2", s2),
            ("surface-3", s3),
            ("border", border),
            ("border-strong", strong),
            ("field", field),
            ("head", head),
            ("pop", over(0.03)),
            ("solid", hex(panel)),
            ("text", hex(text)),
            ("text-2", hex(mix(text, panel, 0.28))),
            ("text-3", hex(mix(text, panel, 0.46))),
            ("accent", hex(accent)),
            ("accent-soft", rgba(accent, if dark { 0.18 } else { 0.13 })),
            ("on-accent", ink_on(accent).into()),
            ("good", self.good.clone()),
            ("warn", self.warn.clone()),
            ("bad", self.bad.clone()),
            ("shadow", if dark { "0 8px 28px rgba(0, 0, 0, 0.5)".into() } else { "0 8px 28px rgba(20, 24, 33, 0.18)".into() }),
            ("scrim", if dark { "rgba(0, 0, 0, 0.5)".into() } else { "rgba(20, 24, 33, 0.28)".into() }),
        ];
        // Saved colours are only ever used once they parse, so nothing else can reach the page.
        for (_, value) in v.iter_mut().filter(|(k, _)| matches!(*k, "good" | "warn" | "bad")) {
            *value = hex(rgb(value));
        }
        let mut out: String = v.iter().map(|(k, x)| format!("--{k}:{x};")).collect();
        out.push_str(if dark { "color-scheme:dark;" } else { "color-scheme:light;" });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_round_trip() {
        assert_eq!(parse_hex("#4a8df6"), Some((74, 141, 246)));
        assert_eq!(parse_hex("fff"), Some((255, 255, 255)));
        assert_eq!(parse_hex("#12"), None);
        assert_eq!(parse_hex("red}é"), None);
        for c in [(74, 141, 246), (0, 0, 0), (255, 255, 255), (201, 138, 155), (12, 200, 90)] {
            let (h, s, v) = to_hsv(c);
            assert_eq!(from_hsv(h, s, v), c);
        }
    }

    #[test]
    fn presets_are_readable() {
        for t in presets() {
            let (panel, text) = (rgb(&t.panel), rgb(&t.text));
            assert!(contrast(panel, text) >= 7.0, "{} text", t.name);
            assert!(contrast(panel, mix(text, panel, 0.46)) >= 3.4, "{} quiet text", t.name);
            assert!(contrast(panel, rgb(&t.accent)) >= 3.0, "{} accent", t.name);
        }
    }

    #[test]
    fn custom_themes() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(current(&db).id, "dark");
        let mut a = duplicate(&db, &presets()[5]).unwrap();
        assert_eq!((a.id.as_str(), a.name.as_str()), ("custom-1", "Midnight copy"));
        assert_eq!(duplicate(&db, &a).unwrap().name, "Midnight copy 2");
        a.accent = "#ff0000".into();
        store(&db, &a).unwrap();
        select(&db, &a.id).unwrap();
        assert_eq!(current(&db).accent, "#ff0000");
        assert!(current(&db).canvas().starts_with("linear-gradient(135deg"));
        delete(&db, &a.id).unwrap();
        assert_eq!(current(&db).id, "dark", "falls back when the theme is gone");
        a.good = "red;} body{display:none".into();
        assert!(!a.vars().contains("display"));
    }
}
