//! Phone access. When turned on in Settings, a small web server inside the app serves a
//! phone-sized Command Center (`crates/app/phone/`) plus a JSON API over the same database,
//! so the phone and the PC always show the same data.
//!
//! - Reachable on the home network and over Tailscale (it listens on every interface).
//! - Every API call needs the pairing code (`phone.token`), shown in Settings as a QR code.
//! - The server has its own database connection. Its writes bump [`bump`] and tell the
//!   window to re-read; the window's writes bump it too, which wakes the phone's long poll.
//! - The assistant runs on the PC: the phone sends commands into the window's runtime and
//!   reads a JSON copy of the conversation.

mod api;

use futures_util::StreamExt;
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const ENABLED_KEY: &str = "phone.enabled";
pub const TOKEN_KEY: &str = "phone.token";
/// Dev builds use the next port so they can run beside the installed copy.
pub const PORT: u16 = if cfg!(debug_assertions) { 47_822 } else { 47_821 };

const INDEX: &str = include_str!("../../phone/index.html");
const APP_JS: &str = include_str!("../../phone/app.js");
const APP_CSS: &str = include_str!("../../phone/app.css");
const SW_JS: &str = "self.addEventListener('fetch', () => {});";

// ---------------------------------------------------------------------------------------
// Change counters (data and assistant), shared by the window and the server threads.

#[derive(Default)]
struct Revs {
    data: u64,
    ai: u64,
}

fn revs() -> &'static (Mutex<Revs>, Condvar) {
    static R: OnceLock<(Mutex<Revs>, Condvar)> = OnceLock::new();
    R.get_or_init(|| (Mutex::new(Revs { data: 1, ai: 1 }), Condvar::new()))
}

/// Something in the database changed (called after every write, from either side).
pub fn bump() {
    let (m, cv) = revs();
    m.lock().unwrap().data += 1;
    cv.notify_all();
}

fn bump_ai() {
    let (m, cv) = revs();
    m.lock().unwrap().ai += 1;
    cv.notify_all();
}

fn current() -> (u64, u64) {
    let r = revs().0.lock().unwrap();
    (r.data, r.ai)
}

/// Block until either counter differs from what the phone has, or `max` passes.
fn wait(data: u64, ai: u64, max: Duration) -> (u64, u64) {
    let (m, cv) = revs();
    let guard = m.lock().unwrap();
    let (r, _) = cv
        .wait_timeout_while(guard, max, |r| r.data == data && r.ai == ai)
        .unwrap();
    (r.data, r.ai)
}

// ---------------------------------------------------------------------------------------
// Bridge to the window's runtime.

pub enum ToUi {
    /// The phone changed data: re-read everything.
    Refresh,
    AiSend(String),
    AiDecide { item: usize, idx: Option<usize>, apply: bool },
    AiStop,
    AiRetry,
    AiNew,
}

fn ui_tx() -> &'static Mutex<Option<futures_channel::mpsc::UnboundedSender<ToUi>>> {
    static TX: OnceLock<Mutex<Option<futures_channel::mpsc::UnboundedSender<ToUi>>>> = OnceLock::new();
    TX.get_or_init(|| Mutex::new(None))
}

fn to_ui(msg: ToUi) {
    if let Some(tx) = ui_tx().lock().unwrap().as_ref() {
        let _ = tx.unbounded_send(msg);
    }
}

fn assistant_json() -> &'static Mutex<Value> {
    static A: OnceLock<Mutex<Value>> = OnceLock::new();
    A.get_or_init(|| Mutex::new(json!({ "items": [], "busy": false })))
}

/// Run inside the shell: starts/stops the server with the setting, applies phone changes
/// to the window and mirrors the assistant conversation for the phone.
pub fn use_phone_bridge() {
    use crate::state::use_ui;
    use crate::store::use_store;
    use crate::widgets::assistant::chat;
    use dioxus::prelude::*;

    let store = use_store();
    let ui = use_ui();

    let s = store.clone();
    use_future(move || {
        let store = s.clone();
        async move {
            let (tx, mut rx) = futures_channel::mpsc::unbounded::<ToUi>();
            *ui_tx().lock().unwrap() = Some(tx);
            while let Some(msg) = rx.next().await {
                match msg {
                    ToUi::Refresh => store.touch(),
                    ToUi::AiSend(text) => chat::send(&store, ui, &text),
                    ToUi::AiDecide { item, idx: Some(i), apply } => chat::decide(&store, ui, item, i, apply),
                    ToUi::AiDecide { item, idx: None, apply } => chat::decide_all(&store, ui, item, apply),
                    ToUi::AiStop => chat::stop(),
                    ToUi::AiRetry => chat::retry(&store, ui),
                    ToUi::AiNew => chat::new_chat(),
                }
            }
        }
    });

    // Start or stop with the setting.
    let s = store.clone();
    use_effect(move || {
        let on = s.read(|db| db.setting(ENABLED_KEY)).as_deref() == Some("1");
        if on {
            let token = ensure_token(&s);
            let path = s.peek(|db| db.path().to_path_buf());
            if let Err(e) = start(path, token) {
                ui.error(format!("Phone access couldn't start: {e}"));
            }
        } else {
            stop();
        }
    });

    // Mirror the conversation.
    let s = store.clone();
    use_effect(move || {
        let h12 = *ui.h12.read();
        let items = chat::TRANSCRIPT.read();
        let out: Vec<Value> = items
            .iter()
            .map(|it| match it {
                chat::Item::User(t) => json!({ "kind": "user", "text": t }),
                chat::Item::Assistant { text, streaming } => json!({ "kind": "assistant", "text": text, "streaming": streaming }),
                chat::Item::Notice { text, error } => json!({ "kind": "notice", "text": text, "error": error }),
                chat::Item::Proposal { summary, changes } => json!({
                    "kind": "proposal",
                    "summary": summary,
                    "changes": changes.iter().map(|(c, st)| {
                        let (status, detail) = match st {
                            chat::Status::Pending => ("pending", String::new()),
                            chat::Status::Applied(m) => ("applied", m.clone()),
                            chat::Status::Skipped => ("skipped", String::new()),
                            chat::Status::Failed(e) => ("failed", e.clone()),
                        };
                        json!({
                            "text": s.peek(|db| cc_core::ai::describe(db, c, h12)),
                            "reason": c.reason,
                            "status": status,
                            "detail": detail,
                        })
                    }).collect::<Vec<_>>(),
                }),
            })
            .collect();
        let has_key = crate::widgets::assistant::key::load().is_some();
        *assistant_json().lock().unwrap() = json!({
            "items": out,
            "busy": *chat::BUSY.read(),
            "activity": *chat::ACTIVITY.read(),
            "can_retry": *chat::CAN_RETRY.read(),
            "has_key": has_key,
        });
        bump_ai();
    });
}

fn ensure_token(store: &crate::store::Store) -> String {
    if let Some(t) = store.setting(TOKEN_KEY).filter(|t| t.len() >= 12) {
        return t;
    }
    let t = new_token();
    store.set_setting_quiet(TOKEN_KEY, &t);
    t
}

/// Twelve characters from an unambiguous alphabet (no 0/O, 1/I/L): about 58 bits.
pub fn new_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut out = String::new();
    while out.len() < 12 {
        // Each RandomState is seeded from the OS's random source.
        let mut h = RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        let mut v = h.finish();
        for _ in 0..6 {
            out.push(ALPHABET[(v % ALPHABET.len() as u64) as usize] as char);
            v /= ALPHABET.len() as u64;
        }
    }
    out.truncate(12);
    out
}

/// "ABCD-EFGH-JKMN" for reading off the screen.
pub fn pretty_token(t: &str) -> String {
    t.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("-")
}

/// Addresses a phone can use: (label, ip), Tailscale first.
pub fn addresses() -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for iface in if_addrs::get_if_addrs().unwrap_or_default() {
        let std::net::IpAddr::V4(ip) = iface.ip() else { continue };
        let o = ip.octets();
        let label = if o[0] == 100 && (64..128).contains(&o[1]) {
            "Tailscale"
        } else if ip.is_private() && !iface.name.to_lowercase().contains("vethernet") {
            "Wi-Fi / home network"
        } else {
            continue;
        };
        out.push((label, ip.to_string()));
    }
    out.sort_by_key(|(l, _)| *l != "Tailscale");
    out.dedup();
    out
}

pub fn url_for(ip: &str, token: &str) -> String {
    format!("http://{ip}:{PORT}/#pair={token}")
}

pub fn is_running() -> bool {
    server_slot().lock().unwrap().is_some()
}

// ---------------------------------------------------------------------------------------
// Server.

struct Running {
    server: Arc<tiny_http::Server>,
    path: PathBuf,
}

fn server_slot() -> &'static Mutex<Option<Running>> {
    static S: OnceLock<Mutex<Option<Running>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None))
}

fn token() -> &'static Mutex<String> {
    static T: OnceLock<Mutex<String>> = OnceLock::new();
    T.get_or_init(|| Mutex::new(String::new()))
}

/// Start serving (or just update the pairing code if already running on this database).
pub fn start(path: PathBuf, tok: String) -> anyhow::Result<()> {
    *token().lock().unwrap() = tok;
    let mut slot = server_slot().lock().unwrap();
    if slot.as_ref().is_some_and(|r| r.path == path) {
        return Ok(());
    }
    if let Some(old) = slot.take() {
        old.server.unblock();
    }
    let server = Arc::new(tiny_http::Server::http(("0.0.0.0", PORT)).map_err(|e| anyhow::anyhow!("port {PORT}: {e}"))?);
    let db = Arc::new(Mutex::new(cc_core::Db::open(&path)?));
    let srv = server.clone();
    std::thread::Builder::new().name("phone-server".into()).spawn(move || {
        for rq in srv.incoming_requests() {
            let db = db.clone();
            std::thread::spawn(move || handle(rq, &db));
        }
    })?;
    *slot = Some(Running { server, path });
    Ok(())
}

pub fn stop() {
    if let Some(r) = server_slot().lock().unwrap().take() {
        r.server.unblock();
    }
}

fn header(name: &str, value: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

fn respond(rq: tiny_http::Request, status: u16, ctype: &str, body: Vec<u8>) {
    let resp = tiny_http::Response::from_data(body)
        .with_status_code(status)
        .with_header(header("Content-Type", ctype))
        .with_header(header("Cache-Control", "no-store"));
    let _ = rq.respond(resp);
}

fn respond_json(rq: tiny_http::Request, status: u16, v: &Value) {
    respond(rq, status, "application/json; charset=utf-8", v.to_string().into_bytes());
}

/// Wrong codes are counted; after 20 in ten minutes every API call is refused for a while,
/// so the pairing code can't be guessed by trying them all.
fn locked_out(failed: bool) -> bool {
    static F: OnceLock<Mutex<(Instant, u32)>> = OnceLock::new();
    let mut f = F.get_or_init(|| Mutex::new((Instant::now(), 0))).lock().unwrap();
    if f.0.elapsed() > Duration::from_secs(600) {
        *f = (Instant::now(), 0);
    }
    if failed {
        f.1 += 1;
    }
    f.1 >= 20
}

fn authorized(rq: &tiny_http::Request) -> bool {
    let want = token().lock().unwrap().clone();
    let got = rq.headers().iter().find(|h| h.field.equiv("X-Token")).map(|h| h.value.as_str().trim().replace('-', "").to_uppercase());
    match got {
        Some(g) if !want.is_empty() && g.len() == want.len() => {
            // Compare every byte so timing doesn't reveal how much matched.
            g.bytes().zip(want.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
        }
        _ => false,
    }
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let q = url.split_once('?')?.1;
    q.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == key).then(|| v.replace("%2D", "-").replace("%3A", ":"))
    })
}

fn handle(mut rq: tiny_http::Request, db: &Mutex<cc_core::Db>) {
    let url = rq.url().to_string();
    let path = url.split('?').next().unwrap_or("/").to_string();
    let method = rq.method().clone();

    // The page itself holds no data, so it's served without the code.
    match path.as_str() {
        "/" | "/index.html" => return respond(rq, 200, "text/html; charset=utf-8", INDEX.as_bytes().to_vec()),
        "/app.js" => return respond(rq, 200, "text/javascript; charset=utf-8", APP_JS.as_bytes().to_vec()),
        "/app.css" => return respond(rq, 200, "text/css; charset=utf-8", APP_CSS.as_bytes().to_vec()),
        "/sw.js" => return respond(rq, 200, "text/javascript", SW_JS.as_bytes().to_vec()),
        "/icon-192.png" => return respond(rq, 200, "image/png", icon_png(192)),
        "/icon-512.png" => return respond(rq, 200, "image/png", icon_png(512)),
        "/manifest.webmanifest" => {
            let m = json!({
                "name": "Command Center",
                "short_name": "Command Center",
                "start_url": "/",
                "display": "standalone",
                "background_color": "#0e1014",
                "theme_color": "#0e1014",
                "icons": [
                    { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png" },
                    { "src": "/icon-512.png", "sizes": "512x512", "type": "image/png" },
                ],
            });
            return respond(rq, 200, "application/manifest+json", m.to_string().into_bytes());
        }
        _ => {}
    }
    // Lets the Android app find this PC on the Wi-Fi. Says nothing about the data.
    if path == "/api/hello" {
        let name = std::env::var("COMPUTERNAME").unwrap_or_default();
        return respond_json(rq, 200, &json!({ "app": "command-center", "name": name, "version": env!("CARGO_PKG_VERSION") }));
    }
    if !path.starts_with("/api/") {
        return respond(rq, 404, "text/plain", b"Not found".to_vec());
    }
    if locked_out(false) {
        return respond_json(rq, 429, &json!({ "error": "Too many wrong pairing codes. Try again in a few minutes." }));
    }
    if !authorized(&rq) {
        locked_out(true);
        return respond_json(rq, 401, &json!({ "error": "Wrong pairing code" }));
    }

    match (method, path.as_str()) {
        (tiny_http::Method::Get, "/api/wait") => {
            let have_data = query_param(&url, "rev").and_then(|v| v.parse().ok()).unwrap_or(0);
            let have_ai = query_param(&url, "ai").and_then(|v| v.parse().ok()).unwrap_or(0);
            let (data, ai) = wait(have_data, have_ai, Duration::from_secs(25));
            respond_json(rq, 200, &json!({ "rev": data, "ai": ai }));
        }
        (tiny_http::Method::Get, "/api/state") => {
            let from = query_param(&url, "from").and_then(|v| v.parse().ok());
            let to = query_param(&url, "to").and_then(|v| v.parse().ok());
            let (rev, ai) = current();
            let mut db = db.lock().unwrap();
            let mut v = api::state(&mut db, from, to);
            v["rev"] = json!(rev);
            v["ai"] = json!(ai);
            respond_json(rq, 200, &v);
        }
        (tiny_http::Method::Get, "/api/assistant") => {
            let v = assistant_json().lock().unwrap().clone();
            respond_json(rq, 200, &v);
        }
        (tiny_http::Method::Post, "/api/op") => {
            let mut body = String::new();
            if rq.as_reader().take(4 << 20).read_to_string(&mut body).is_err() {
                return respond_json(rq, 400, &json!({ "error": "unreadable request" }));
            }
            let Ok(req) = serde_json::from_str::<Value>(&body) else {
                return respond_json(rq, 400, &json!({ "error": "bad JSON" }));
            };
            let out = {
                let mut db = db.lock().unwrap();
                api::op(&mut db, &req)
            };
            match out {
                Ok(api::Outcome { result, changed, undo }) => {
                    if changed {
                        bump();
                        to_ui(ToUi::Refresh);
                    }
                    respond_json(rq, 200, &json!({ "ok": true, "result": result, "undo": undo, "changed": changed }));
                }
                Err(e) => respond_json(rq, 200, &json!({ "ok": false, "error": format!("{e:#}") })),
            }
        }
        _ => respond_json(rq, 404, &json!({ "error": "unknown endpoint" })),
    }
}

fn icon_png(size: u32) -> Vec<u8> {
    static CACHE: OnceLock<Mutex<Vec<(u32, Vec<u8>)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
    let mut c = cache.lock().unwrap();
    if let Some((_, b)) = c.iter().find(|(s, _)| *s == size) {
        return b.clone();
    }
    let b = crate::notify::png(&crate::icon_art::icon_rgba(size), size);
    c.push((size, b.clone()));
    b
}
