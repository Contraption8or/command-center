//! Everything that can be docked in a workspace: each module's full view, plus smaller panels
//! made to sit beside other work. A panel's id is stored in saved workspaces, so never rename one.

use crate::icons;
use crate::widgets::{self, REGISTRY};
use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct Panel {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub render: fn() -> Element,
}

static SMALL: [Panel; 5] = [
    Panel { id: "today", title: "Today", icon: icons::CHECK, render: widgets::tasks::today },
    Panel { id: "upcoming", title: "Upcoming", icon: icons::FLAG, render: widgets::events::upcoming },
    Panel { id: "schedule", title: "Schedule", icon: icons::CLOCK, render: widgets::routine::schedule },
    Panel { id: "tracker", title: "Habit tracker", icon: icons::HABITS, render: widgets::habits::tracker },
    Panel { id: "status", title: "Project status", icon: icons::PROJECTS, render: widgets::projects::status },
];

pub fn all() -> impl Iterator<Item = Panel> {
    REGISTRY.iter().map(|w| Panel { id: w.id, title: w.title, icon: w.icon, render: w.full }).chain(SMALL)
}

pub fn get(id: &str) -> Option<Panel> {
    all().find(|p| p.id == id)
}

/// A panel's contents. Always key it by id: each panel has its own hooks.
#[component]
pub fn PanelBody(id: &'static str) -> Element {
    match get(id) {
        Some(p) => (p.render)(),
        None => rsx! {},
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<_> = super::all().map(|p| p.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }
}
