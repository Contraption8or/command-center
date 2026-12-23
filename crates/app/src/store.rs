//! UI-side handle to the database.
//!
//! Reads are synchronous and run during render — local SQLite answers in microseconds, so
//! there is never a loading state. `read` subscribes the calling component to a revision
//! signal; `write` bumps it, so every component that read data re-renders after a change.

use cc_core::Db;
use dioxus::prelude::*;
use futures_channel::mpsc::{unbounded, UnboundedSender};
use futures_util::StreamExt;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    /// Every open window's store, so a change made in one shows in the others.
    static WINDOWS: RefCell<Vec<(u64, UnboundedSender<()>)>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone)]
pub struct Store {
    db: Rc<RefCell<Db>>,
    /// Which window this belongs to.
    window: u64,
    rev: Signal<u64>,
    /// The last failed write, shown as an error toast by the shell, so nothing fails silently.
    pub error: Signal<Option<String>>,
}

impl Store {
    pub fn new(db: Db) -> Self {
        Self::over(Rc::new(RefCell::new(db)))
    }

    /// A store for another window over the same open database.
    pub fn over(db: Rc<RefCell<Db>>) -> Self {
        thread_local!(static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) });
        let window = NEXT.replace(NEXT.get() + 1);
        Self { db, window, rev: Signal::new(0), error: Signal::new(None) }
    }

    pub fn shared(&self) -> Rc<RefCell<Db>> {
        self.db.clone()
    }

    fn tell_others(&self) {
        WINDOWS.with_borrow_mut(|w| w.retain(|(id, tx)| *id == self.window || tx.unbounded_send(()).is_ok()));
    }

    /// Read from the database and subscribe the current component to future writes.
    pub fn read<R>(&self, f: impl FnOnce(&Db) -> R) -> R {
        let _ = (self.rev)();
        f(&self.db.borrow())
    }

    /// Read without subscribing (event handlers, one-off lookups).
    pub fn peek<R>(&self, f: impl FnOnce(&Db) -> R) -> R {
        f(&self.db.borrow())
    }

    /// Mutate, then notify every subscribed component.
    pub fn write<R>(&self, f: impl FnOnce(&mut Db) -> anyhow::Result<R>) -> anyhow::Result<R> {
        let out = f(&mut self.db.borrow_mut());
        if let Err(e) = &out {
            let mut err = self.error;
            err.set(Some(format!("{e:#}")));
        }
        let mut rev = self.rev;
        rev += 1;
        crate::phone::bump();
        self.tell_others();
        out
    }

    /// Re-render everything that read data, without writing (another connection, such as
    /// the phone server, changed the database).
    pub fn touch(&self) {
        let mut rev = self.rev;
        rev += 1;
        self.tell_others();
    }

    pub fn setting(&self, key: &str) -> Option<String> {
        self.peek(|db| db.setting(key))
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        let _ = self.write(|db| db.set_setting(key, value));
    }

    /// Save a setting nothing on screen shows (e.g. the window position) without re-rendering.
    pub fn set_setting_quiet(&self, key: &str, value: &str) {
        if let Err(e) = self.peek(|db| db.set_setting(key, value)) {
            let mut err = self.error;
            err.set(Some(format!("{e:#}")));
        }
    }
}

/// Re-render this window when another one changes something (call once per window).
pub fn use_window_sync() {
    let store = use_store();
    use_future(move || {
        let store = store.clone();
        async move {
            let (tx, mut rx) = unbounded();
            WINDOWS.with_borrow_mut(|w| w.push((store.window, tx)));
            while rx.next().await.is_some() {
                let mut rev = store.rev;
                rev += 1;
            }
        }
    });
}

pub fn use_store() -> Store {
    use_context::<Store>()
}
