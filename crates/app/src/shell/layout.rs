//! Workspaces: named arrangements of docked panels. A layout is a tree of splits whose leaves
//! are groups of tabs. Each panel appears at most once in a workspace.

use crate::panels;
use cc_core::Db;
use serde::{Deserialize, Serialize};

const KEY: &str = "workspaces";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Node {
    Split {
        /// Side by side (otherwise stacked).
        row: bool,
        /// First child's share, 0–1.
        ratio: f64,
        a: Box<Node>,
        b: Box<Node>,
    },
    Group {
        tabs: Vec<String>,
        active: String,
    },
}

/// Where a dragged panel lands on a group (or, for `Edge`, on the whole workspace).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "left" => Side::Left,
            "right" => Side::Right,
            "top" => Side::Top,
            "bottom" => Side::Bottom,
            _ => return None,
        })
    }
}

pub fn group(tabs: &[&str]) -> Node {
    Node::Group { tabs: tabs.iter().map(|s| s.to_string()).collect(), active: tabs.first().unwrap_or(&"").to_string() }
}

pub fn row(ratio: f64, a: Node, b: Node) -> Node {
    Node::Split { row: true, ratio, a: Box::new(a), b: Box::new(b) }
}

pub fn col(ratio: f64, a: Node, b: Node) -> Node {
    Node::Split { row: false, ratio, a: Box::new(a), b: Box::new(b) }
}

fn beside(old: Node, new: Node, side: Side, share: f64) -> Node {
    match side {
        Side::Left => row(share, new, old),
        Side::Right => row(1.0 - share, old, new),
        Side::Top => col(share, new, old),
        Side::Bottom => col(1.0 - share, old, new),
    }
}

impl Node {
    pub fn panels(&self) -> Vec<&str> {
        match self {
            Node::Group { tabs, .. } => tabs.iter().map(String::as_str).collect(),
            Node::Split { a, b, .. } => {
                let mut v = a.panels();
                v.extend(b.panels());
                v
            }
        }
    }

    pub fn has(&self, id: &str) -> bool {
        self.panels().contains(&id)
    }

    /// The tree without `id` (groups left empty disappear), or `None` if nothing is left.
    pub fn without(self, id: &str) -> Option<Node> {
        match self {
            Node::Group { mut tabs, mut active } => {
                if let Some(i) = tabs.iter().position(|t| t == id) {
                    tabs.remove(i);
                    if active == id {
                        active = tabs.get(i).or(tabs.last()).cloned().unwrap_or_default();
                    }
                }
                (!tabs.is_empty()).then_some(Node::Group { tabs, active })
            }
            Node::Split { row, ratio, a, b } => match (a.without(id), b.without(id)) {
                (Some(a), Some(b)) => Some(Node::Split { row, ratio, a: Box::new(a), b: Box::new(b) }),
                (one, two) => one.or(two),
            },
        }
    }

    /// Run `f` on the group holding `id`.
    fn edit_group(&mut self, id: &str, f: &mut dyn FnMut(&mut Node)) -> bool {
        match self {
            Node::Group { tabs, .. } => {
                let here = tabs.iter().any(|t| t == id);
                if here {
                    f(self);
                }
                here
            }
            Node::Split { a, b, .. } => a.edit_group(id, f) || b.edit_group(id, f),
        }
    }

    pub fn activate(&mut self, id: &str) -> bool {
        self.edit_group(id, &mut |n| {
            if let Node::Group { active, .. } = n {
                *active = id.to_string();
            }
        })
    }

    /// Set the ratio of the split at `path` ("a"/"b" steps from the root).
    pub fn set_ratio(&mut self, path: &str, value: f64) -> bool {
        match self {
            Node::Split { ratio, a, b, .. } => match path.chars().next() {
                None => {
                    *ratio = value.clamp(0.05, 0.95);
                    true
                }
                Some('a') => a.set_ratio(&path[1..], value),
                Some('b') => b.set_ratio(&path[1..], value),
                _ => false,
            },
            Node::Group { .. } => false,
        }
    }

    /// Drop panels this version doesn't have, and repeats.
    fn cleaned(self, seen: &mut Vec<String>) -> Option<Node> {
        match self {
            Node::Group { tabs, active } => {
                let tabs: Vec<String> = tabs
                    .into_iter()
                    .filter(|t| {
                        let ok = panels::get(t).is_some() && !seen.contains(t);
                        if ok {
                            seen.push(t.clone());
                        }
                        ok
                    })
                    .collect();
                let active = if tabs.contains(&active) { active } else { tabs.first()?.clone() };
                Some(Node::Group { tabs, active })
            }
            Node::Split { row, ratio, a, b } => match (a.cleaned(seen), b.cleaned(seen)) {
                (Some(a), Some(b)) => Some(Node::Split { row, ratio: ratio.clamp(0.05, 0.95), a: Box::new(a), b: Box::new(b) }),
                (one, two) => one.or(two),
            },
        }
    }
}

/// Take `id` out of wherever it is, then put it back with `place`. Nothing changes if `place`
/// doesn't find its spot.
fn relocate(root: &mut Option<Node>, id: &str, place: impl FnOnce(&mut Node) -> bool) -> bool {
    let before = root.clone();
    let mut rest = root.take().and_then(|r| r.without(id));
    let ok = match &mut rest {
        Some(r) => place(r),
        None => {
            rest = Some(group(&[id]));
            true
        }
    };
    *root = if ok { rest } else { before.clone() };
    ok && *root != before
}

/// Dock `id` as a tab in the group holding `target`, before the tab `before` (or last).
pub fn dock_tab(root: &mut Option<Node>, id: &str, target: &str, before: Option<&str>) -> bool {
    // Dropped on its own group: any other tab there still identifies the group.
    let Some(anchor) = anchor(root, id, target) else { return false };
    relocate(root, id, |r| {
        r.edit_group(&anchor, &mut |n| {
            if let Node::Group { tabs, active } = n {
                let at = before.and_then(|b| tabs.iter().position(|t| t == b)).unwrap_or(tabs.len());
                tabs.insert(at, id.to_string());
                *active = id.to_string();
            }
        })
    })
}

/// Split the group holding `target`, with `id` on `side` of it.
pub fn dock_side(root: &mut Option<Node>, id: &str, target: &str, side: Side) -> bool {
    let Some(anchor) = anchor(root, id, target) else { return false };
    relocate(root, id, |r| {
        r.edit_group(&anchor, &mut |n| {
            let old = std::mem::replace(n, group(&[]));
            *n = beside(old, group(&[id]), side, 0.5);
        })
    })
}

/// Dock `id` along a whole edge of the workspace.
pub fn dock_edge(root: &mut Option<Node>, id: &str, side: Side) -> bool {
    relocate(root, id, |r| {
        let old = std::mem::replace(r, group(&[]));
        *r = beside(old, group(&[id]), side, 0.28);
        true
    })
}

/// A tab other than `id` in `target`'s group. `None` when `id` is alone there.
fn anchor(root: &Option<Node>, id: &str, target: &str) -> Option<String> {
    if id != target {
        return Some(target.to_string());
    }
    let mut found = None;
    root.clone()?.edit_group(target, &mut |n| {
        if let Node::Group { tabs, .. } = n {
            found = tabs.iter().find(|t| *t != id).cloned();
        }
    });
    found
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: u32,
    pub name: String,
    pub root: Option<Node>,
    /// The layout "Reset" goes back to.
    pub saved: Option<Node>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspaces {
    pub current: u32,
    pub list: Vec<Workspace>,
}

impl Default for Workspaces {
    fn default() -> Self {
        let presets = [
            ("Plan", row(0.74, group(&["planner"]), col(0.56, group(&["progress"]), group(&["tracker", "schedule"])))),
            (
                "Overview",
                row(
                    0.36,
                    group(&["today"]),
                    row(0.5, col(0.5, group(&["upcoming", "schedule"]), group(&["tracker"])), col(0.6, group(&["progress"]), group(&["status"]))),
                ),
            ),
            ("Projects", row(0.7, group(&["projects"]), col(0.5, group(&["today"]), group(&["notes"])))),
            ("Calendar", row(0.78, group(&["events"]), group(&["today", "schedule"]))),
            ("Focus", row(0.42, group(&["today"]), group(&["notes", "assistant"]))),
        ];
        let list = presets
            .into_iter()
            .enumerate()
            .map(|(i, (name, n))| Workspace { id: i as u32 + 1, name: name.into(), root: Some(n.clone()), saved: Some(n) })
            .collect();
        Workspaces { current: 1, list }
    }
}

impl Workspaces {
    pub fn load(db: &Db) -> Self {
        let mut w: Workspaces = db.setting(KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        for s in &mut w.list {
            s.root = s.root.take().and_then(|n| n.cleaned(&mut Vec::new()));
            s.saved = s.saved.take().and_then(|n| n.cleaned(&mut Vec::new()));
        }
        if w.list.is_empty() {
            return Self::default();
        }
        if !w.list.iter().any(|s| s.id == w.current) {
            w.current = w.list[0].id;
        }
        w
    }

    pub fn json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn cur(&self) -> &Workspace {
        self.list.iter().find(|s| s.id == self.current).unwrap_or(&self.list[0])
    }

    pub fn cur_mut(&mut self) -> &mut Workspace {
        let i = self.list.iter().position(|s| s.id == self.current).unwrap_or(0);
        &mut self.list[i]
    }

    /// Add a workspace after the current one and switch to it.
    pub fn add(&mut self, name: &str, root: Option<Node>) {
        let taken = |n: &str| self.list.iter().any(|s| s.name.eq_ignore_ascii_case(n));
        let base = if name.trim().is_empty() { "Workspace" } else { name.trim() }.to_string();
        let name = if taken(&base) { (2..).map(|i| format!("{base} {i}")).find(|n| !taken(n)).unwrap() } else { base };
        let id = self.list.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let at = self.list.iter().position(|s| s.id == self.current).map_or(self.list.len(), |i| i + 1);
        self.list.insert(at, Workspace { id, name, saved: root.clone(), root });
        self.current = id;
    }

    /// Remove a workspace. The last one can't be removed.
    pub fn remove(&mut self, id: u32) -> bool {
        let Some(i) = self.list.iter().position(|s| s.id == id) else { return false };
        if self.list.len() == 1 {
            return false;
        }
        self.list.remove(i);
        if self.current == id {
            self.current = self.list[i.min(self.list.len() - 1)].id;
        }
        true
    }

    pub fn shift(&mut self, id: u32, by: isize) {
        if let Some(i) = self.list.iter().position(|s| s.id == id) {
            let to = i as isize + by;
            if (0..self.list.len() as isize).contains(&to) {
                self.list.swap(i, to as usize);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Option<Node> {
        Some(row(0.5, group(&["tasks", "notes"]), group(&["events"])))
    }

    #[test]
    fn docks_tabs_and_sides() {
        let mut t = tree();
        assert!(dock_tab(&mut t, "events", "tasks", Some("notes")));
        assert_eq!(t, Some(Node::Group { tabs: vec!["tasks".into(), "events".into(), "notes".into()], active: "events".into() }), "emptied group goes away");
        let mut t = tree();
        assert!(dock_side(&mut t, "notes", "events", Side::Bottom));
        assert_eq!(t, Some(row(0.5, group(&["tasks"]), col(0.5, group(&["events"]), group(&["notes"])))));
        // Splitting a group with one of its own tabs.
        let mut t = tree();
        assert!(dock_side(&mut t, "notes", "notes", Side::Right));
        assert_eq!(t, Some(row(0.5, row(0.5, group(&["tasks"]), group(&["notes"])), group(&["events"]))));
        // A panel alone in its group can't be split from itself.
        let mut t = tree();
        assert!(!dock_side(&mut t, "events", "events", Side::Left));
        assert!(!dock_tab(&mut t, "habits", "missing", None));
        assert_eq!(t, tree());
        assert!(dock_edge(&mut t, "habits", Side::Left));
        assert_eq!(t.as_ref().unwrap().panels(), ["habits", "tasks", "notes", "events"]);
        let mut none = None;
        assert!(dock_edge(&mut none, "tasks", Side::Left));
        assert_eq!(none, Some(group(&["tasks"])));
    }

    #[test]
    fn reorder_ratio_and_close() {
        let mut t = tree();
        assert!(dock_tab(&mut t, "notes", "tasks", Some("tasks")));
        assert_eq!(t.as_ref().unwrap().panels(), ["notes", "tasks", "events"]);
        assert!(t.as_mut().unwrap().set_ratio("", 0.99));
        assert!(!t.as_mut().unwrap().set_ratio("a", 0.3));
        let t = t.unwrap().without("events").unwrap();
        assert_eq!(t, Node::Group { tabs: vec!["notes".into(), "tasks".into()], active: "notes".into() });
        assert_eq!(group(&["x"]).without("x"), None);
    }

    #[test]
    fn workspaces_persist_and_clean() {
        let db = Db::open_in_memory().unwrap();
        let mut w = Workspaces::load(&db);
        assert_eq!(w, Workspaces::default());
        for s in &w.list {
            assert!(s.root.clone().unwrap().cleaned(&mut Vec::new()) == s.root, "{} uses real panels", s.name);
        }
        w.add("plan", Some(row(0.4, group(&["gone", "tasks"]), group(&["tasks", "notes"]))));
        assert_eq!(w.cur().name, "plan 2");
        db.set_setting(KEY, &w.json()).unwrap();
        let l = Workspaces::load(&db);
        assert_eq!(l.cur().root, Some(row(0.4, group(&["tasks"]), group(&["notes"]))));
        assert!(w.remove(w.current));
        assert_eq!(w.cur().name, "Overview");
        while w.list.len() > 1 {
            assert!(w.remove(w.list[0].id));
        }
        assert!(!w.remove(w.current));
    }
}

pub fn save(store: &crate::store::Store, w: &Workspaces) {
    store.set_setting_quiet(KEY, &w.json());
}
