// Command Center on a phone. Talks to the copy running on the PC (see src/phone/).
// Everything shown comes from /api/state; every change goes through /api/op, and
// /api/wait wakes us when the PC (or another phone) changes something.
'use strict';

// ---------------------------------------------------------------------------------------
// Helpers

const $ = (s, r = document) => r.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const store = {
  get(k, d = null) { try { const v = localStorage.getItem(k); return v === null ? d : v; } catch { return d; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch {} },
  del(k) { try { localStorage.removeItem(k); } catch {} },
};

const ICONS = {
  home: 'M4 4h7v7H4zM13 4h7v4h-7zM13 10h7v10h-7zM4 13h7v7H4z',
  tasks: 'M9 11l3 3 8-8M20 12v7a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h11',
  calendar: 'M5 5h14a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM4 10h16M8 3v4M16 3v4',
  projects: 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
  wallet: 'M4 7h15a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zM4 7l11-3v3M16 13h1',
  habits: 'M12 3v3M12 18v3M3 12h3M18 12h3M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z',
  notes: 'M6 3h9l4 4v13a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM14 3v5h5M9 13h6M9 17h4',
  settings: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
  search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4',
  plus: 'M12 5v14M5 12h14',
  left: 'M19 12H5M11 6l-6 6 6 6',
  right: 'M5 12h14M13 6l6 6-6 6',
  up: 'M12 19V5M6 11l6-6 6 6',
  down: 'M12 5v14M6 13l6 6 6-6',
  trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
  close: 'M6 6l12 12M18 6L6 18',
  pin: 'M9 4h6l-1 6 3 3v2H7v-2l3-3zM12 15v6',
  flag: 'M5 21V4M5 4h11l-2 4 2 4H5',
  sparkle: 'M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 3v4M17 5h4M5 17v3M3.5 18.5h3',
  pencil: 'M4 20h4L19 9l-4-4L4 16v4zM14 6l4 4',
  check: 'M5 12.5l4.5 4.5L19 7.5',
  bell: 'M6.5 16v-5a5.5 5.5 0 0 1 11 0v5l1.5 2h-14zM10 20.5a2 2 0 0 0 4 0',
  clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2',
  more: 'M5 12h.01M12 12h.01M19 12h.01',
  globe: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18',
  copy: 'M9 9h10v10H9zM5 15V5h10',
  refresh: 'M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7',
  chev: 'M9 6l6 6-6 6',
  send: 'M5 12h14M13 6l6 6-6 6',
  stop: 'M7 7h10v10H7z',
  routine: 'M4.5 11a7.5 7.5 0 0 1 13-4l2 2M19.5 4.5V9H15M19.5 13a7.5 7.5 0 0 1-13 4l-2-2M4.5 19.5V15H9',
};
const APK_URL = 'https://github.com/Contraption8or/command-center/releases/latest/download/command-center.apk';
const icon = (n, cls = '') => `<svg class="icon ${cls}" viewBox="0 0 24 24"><path d="${ICONS[n]}"/></svg>`;

// Dates are "YYYY-MM-DD" strings in the PC's local time, like the database.
const pad = (n) => String(n).padStart(2, '0');
const iso = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const parseDay = (s) => { const [y, m, d] = s.split('-').map(Number); return new Date(y, m - 1, d); };
const addDays = (s, n) => { const d = parseDay(s); d.setDate(d.getDate() + n); return iso(d); };
const diffDays = (a, b) => Math.round((parseDay(a) - parseDay(b)) / 86400000);
const parseTs = (s) => { const [d, t] = s.split('T'); const x = parseDay(d); const [h, m] = (t || '0:0').split(':').map(Number); x.setHours(h, m, 0, 0); return x; };
const weekStart = (s) => { const d = parseDay(s); const wd = (d.getDay() + 6) % 7; d.setDate(d.getDate() - wd); return iso(d); };
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const DOW = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const DOW_LONG = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

const LATER = '9999-12-31'; // tasks with no day yet
function dayLabel(d) {
  if (d === LATER) return 'Later';
  const t = S.today, n = diffDays(d, t), x = parseDay(d);
  if (n === 0) return 'Today';
  if (n === 1) return 'Tomorrow';
  if (n === -1) return 'Yesterday';
  if (n >= 2 && n <= 6) return DOW[x.getDay()];
  const md = `${MONTHS[x.getMonth()].slice(0, 3)} ${x.getDate()}`;
  return x.getFullYear() === parseDay(t).getFullYear() ? md : `${md}, ${x.getFullYear()}`;
}
const longDate = (d) => { const x = parseDay(d); return `${DOW_LONG[x.getDay()]}, ${MONTHS[x.getMonth()]} ${x.getDate()}`; };
function fmtTime(hm) {
  if (!hm) return '';
  const [h, m] = hm.split(':').map(Number);
  return S.h12 ? `${h % 12 || 12}:${pad(m)} ${h < 12 ? 'AM' : 'PM'}` : `${h}:${pad(m)}`;
}
const money = (cents) => `${S.currency}${(cents / 100).toLocaleString(undefined, { minimumFractionDigits: 0, maximumFractionDigits: 0 })}`;

function debounce(key, fn, ms = 450) {
  clearTimeout(debounce.t[key]);
  debounce.p[key] = fn;
  debounce.t[key] = setTimeout(() => { delete debounce.p[key]; fn(); }, ms);
}
debounce.t = {}; debounce.p = {};
function flushPending() {
  for (const k of Object.keys(debounce.p)) { clearTimeout(debounce.t[k]); const f = debounce.p[k]; delete debounce.p[k]; f(); }
}

function copyText(text) {
  if (navigator.clipboard && window.isSecureContext) {
    navigator.clipboard.writeText(text).then(() => toast('Copied'), () => fallback());
  } else fallback();
  function fallback() {
    const ta = document.createElement('textarea');
    ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
    document.body.appendChild(ta); ta.select();
    try { document.execCommand('copy'); toast('Copied'); } catch { toast("Couldn't copy", true); }
    ta.remove();
  }
}

// ---------------------------------------------------------------------------------------
// Connection

let TOKEN = store.get('cc.token', '');
{
  const m = location.hash.match(/pair=([A-Za-z0-9-]+)/);
  if (m) { TOKEN = m[1].replace(/-/g, '').toUpperCase(); store.set('cc.token', TOKEN); history.replaceState(null, '', '/'); }
}

let S = null;          // last /api/state
let AI = null;         // last /api/assistant
let online = true;

class Unpaired extends Error {}

async function api(path, body) {
  const res = await fetch(path, {
    method: body ? 'POST' : 'GET',
    headers: { 'X-Token': TOKEN, ...(body ? { 'Content-Type': 'application/json' } : {}) },
    body: body ? JSON.stringify(body) : undefined,
    cache: 'no-store',
  });
  if (res.status === 401) throw new Unpaired();
  if (res.status === 429) throw new Error((await res.json()).error);
  return res.json();
}

function setOnline(ok, why) {
  online = ok;
  const b = $('#banner');
  b.hidden = ok;
  if (!ok) b.textContent = why || "Can't reach Command Center on your PC. Retrying…";
}

function eventRange() {
  // The past week through ten weeks ahead, widened to cover the month being viewed.
  const today = S ? S.today : iso(new Date());
  let from = addDays(today, -7), to = addDays(today, 70);
  if (UI.calMonth) {
    const gStart = weekStart(UI.calMonth), gEnd = addDays(gStart, 41);
    if (gStart < from) from = gStart;
    if (gEnd > to) to = gEnd;
  }
  return [from, to];
}

let loading = null;
async function load() {
  if (loading) { loading.again = true; return loading.p; }
  const run = { again: false };
  run.p = (async () => {
    do {
      run.again = false;
      const [from, to] = eventRange();
      try {
        S = await api(`/api/state?from=${from}&to=${to}`);
        setOnline(true);
        applyTheme();
        render();
      } catch (e) {
        if (e instanceof Unpaired) return showPairing('That code is no longer valid. Enter the current one from Settings → Phone on your PC.');
        setOnline(false);
        throw e;
      }
    } while (run.again);
  })();
  loading = run;
  try { await run.p; } finally { loading = null; }
}

let aiRev = 0;
async function loadAi() {
  try { AI = await api('/api/assistant'); if (VIEW === 'assistant') render(); } catch {}
}

async function poll() {
  for (;;) {
    try {
      const r = await api(`/api/wait?rev=${S ? S.rev : 0}&ai=${aiRev}`);
      setOnline(true);
      if (!S || r.rev !== S.rev) await load();
      if (r.ai !== aiRev) { aiRev = r.ai; await loadAi(); }
    } catch (e) {
      if (e instanceof Unpaired) { started = false; return; }
      setOnline(false);
      await new Promise((r) => setTimeout(r, 3000));
    }
  }
}

async function op(name, args = {}) {
  try {
    const r = await api('/api/op', { op: name, ...args });
    if (!r.ok) { toast(r.error || 'Something went wrong', true); return null; }
    if (r.undo) toast(r.undo, false, () => op('undo'));
    if (r.changed) load().catch(() => {});
    return r;
  } catch (e) {
    if (e instanceof Unpaired) { showPairing(); return null; }
    toast("Couldn't reach your PC, so that wasn't saved", true);
    return null;
  }
}

// ---------------------------------------------------------------------------------------
// UI state

let VIEW = store.get('cc.view', 'home');
const UI = {
  showDone: false,
  calMode: store.get('cc.cal', 'agenda'),
  calMonth: null,
  calDay: null,
  agendaDays: 14,
  notesQuery: '',
  projFilter: 'all',
  showArchived: false,
  routineDay: null,     // 0 = Monday; null = today
  routineAll: true,     // edits to a repeating block change every day it's on
};

function applyTheme() {
  const pick = store.get('cc.theme', 'pc');
  const t = pick === 'pc' ? (S ? S.theme : 'dark') : pick;
  document.body.dataset.theme = ['dark', 'light', 'plum'].includes(t) ? t : 'dark';
  // The PC's own colours, including gradient and custom themes.
  document.body.style.cssText = pick === 'pc' && S && S.theme_vars ? S.theme_vars : '';
  const bg = getComputedStyle(document.body).getPropertyValue('--bg').trim();
  $('meta[name="theme-color"]').setAttribute('content', bg || '#0e1014');
  // Inside the Android app: match the status and navigation bars.
  if (window.CCApp) { try { CCApp.setColors(bg || '#0e1014', document.body.dataset.theme === 'light'); } catch {} }
}

function go(view) {
  flushPending();
  VIEW = view; store.set('cc.view', view);
  closeSheet();
  render();
  window.scrollTo(0, 0);
  if (view === 'assistant') loadAi();
}

// Keep what's being typed (and the caret) when a container is redrawn.
function keepFocus(root, draw) {
  const a = document.activeElement;
  let saved = null;
  if (a && root.contains(a) && a.dataset && a.dataset.k) {
    saved = { k: a.dataset.k, v: a.value, s: a.selectionStart, e: a.selectionEnd, top: a.scrollTop };
  }
  const scrollers = [...root.querySelectorAll('[data-scroll]')].map((el) => [el.dataset.scroll, el.scrollTop]);
  draw();
  for (const [k, top] of scrollers) { const el = root.querySelector(`[data-scroll="${k}"]`); if (el) el.scrollTop = top; }
  if (saved) {
    const el = root.querySelector(`[data-k="${CSS.escape(saved.k)}"]`);
    if (el) {
      if ('value' in el && el.type !== 'checkbox') el.value = saved.v;
      el.focus({ preventScroll: true });
      try { el.setSelectionRange(saved.s, saved.e); } catch {}
      el.scrollTop = saved.top;
    }
  }
}

function render() {
  renderTabs();
  if (!S) { $('#main').innerHTML = '<div class="pair"><p class="muted">Connecting to your PC…</p></div>'; return; }
  const main = $('#main');
  keepFocus(main, () => { main.innerHTML = (SCREENS[VIEW] || SCREENS.home)(); });
  if (SHEET) renderSheet();
}

const TABS = [['home', 'Today', 'home'], ['tasks', 'Tasks', 'tasks'], ['calendar', 'Calendar', 'calendar'], ['notes', 'Notes', 'notes'], ['more', 'More', 'more']];
const MORE_VIEWS = ['routine', 'habits', 'projects', 'assistant', 'zones', 'settings'];
function renderTabs() {
  const cur = MORE_VIEWS.includes(VIEW) ? 'more' : VIEW;
  $('#tabs').innerHTML = TABS.map(([v, label, ic]) => `<button class="${cur === v ? 'on' : ''}" data-a="go" data-v="${v}">${icon(ic)}<span>${label}</span></button>`).join('');
}

// ---------------------------------------------------------------------------------------
// Toast

let toastTimer = null;
function toast(text, error = false, undo = null) {
  const root = $('#toast-root');
  root.innerHTML = `<div class="toast ${error ? 'error' : ''}"><span>${esc(text)}</span>${undo ? '<button data-a="toast-undo">Undo</button>' : ''}</div>`;
  toast.undo = undo;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { root.innerHTML = ''; toast.undo = null; }, undo ? 7000 : 3200);
}

// ---------------------------------------------------------------------------------------
// Sheets (bottom panels for editing)

let SHEET = null; // { title, body: () => html, full, onClose }
function openSheet(s) {
  flushPending();
  SHEET = s;
  const root = $('#sheet-root');
  root.innerHTML = `<div class="scrim" data-a="sheet-close"></div><div class="sheet ${s.full ? 'full' : ''}" role="dialog"><div class="grabber"></div><div class="sheet-head"><h3></h3><button class="icon-btn" data-a="sheet-close">${icon('close')}</button></div><div class="sheet-body" data-scroll="sheet"></div></div>`;
  renderSheet();
  if (!(history.state && history.state.sheet)) history.pushState({ sheet: true }, '');
}
function renderSheet() {
  if (!SHEET) return;
  const root = $('#sheet-root');
  const html = SHEET.body();
  if (html === null) { closeSheet(); return; }
  root.querySelector('.sheet-head h3').innerHTML = typeof SHEET.title === 'function' ? SHEET.title() : esc(SHEET.title || '');
  keepFocus(root, () => { root.querySelector('.sheet-body').innerHTML = html; });
}
function closeSheet(fromHistory = false) {
  if (!SHEET) return;
  flushPending();
  const s = SHEET;
  SHEET = null;
  $('#sheet-root').innerHTML = '';
  if (s.onClose) s.onClose();
  if (!fromHistory && history.state && history.state.sheet) { skipPop = true; history.back(); }
}
// The phone's back button closes a sheet instead of leaving the app.
let skipPop = false;
history.scrollRestoration = 'manual';
window.addEventListener('popstate', () => {
  if (skipPop) {
    skipPop = false;
    // A new sheet opened while the old entry was being removed: give it its own.
    if (SHEET) history.pushState({ sheet: true }, '');
    return;
  }
  if (SHEET) closeSheet(true);
});

// ---------------------------------------------------------------------------------------
// Lookups

const allTasks = () => [...S.today_tasks, ...S.upcoming, ...S.deadlines, ...(PROJECT_TASKS || [])];
const findTask = (id) => allTasks().find((t) => t.id === id);
const findEvent = (id) => S.events.find((e) => e.id === id);
const findNote = (id) => S.notes.find((n) => n.id === id);
const findHabit = (id) => S.habits.find((h) => h.id === id);
const findBlock = (id) => S.routine.find((b) => b.id === id);
const findGoal = (id) => S.goals.find((g) => g.id === id);
const findProject = (id) => S.projects.find((p) => p.id === id);
let PROJECT_TASKS = null;

function projectSelect(k, current, attrs) {
  return `<select data-k="${k}" ${attrs}><option value="">None</option>${S.project_options.map((p) => `<option value="${p.id}" ${p.id === current ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}</select>`;
}

// ---------------------------------------------------------------------------------------
// Tasks

function taskChips(t) {
  const c = [];
  if (t.project_name) c.push(`<span class="chip"><i class="dot" style="background:${esc(t.project_color || 'var(--accent)')}"></i>${esc(t.project_name)}</span>`);
  if (t.due && !t.done) {
    const cls = t.due < S.today ? 'bad' : t.due === S.today ? 'warn' : '';
    c.push(`<span class="chip ${cls}">${icon('flag')}${esc(dayLabel(t.due))}${t.due_time ? ' ' + fmtTime(t.due_time) : ''}</span>`);
  }
  if (t.carried > 0 && !t.done) c.push(`<span class="chip ${t.carried >= 3 ? 'warn' : ''}">↻ ${t.carried}</span>`);
  if (t.remind_daily && !t.done) c.push(`<span class="chip">${icon('bell')}${fmtTime(t.remind_daily)}</span>`);
  if (t.notes && t.notes.trim()) c.push(`<span class="chip">${icon('notes')}</span>`);
  return c.join('');
}

function taskRow(t, { toToday = false } = {}) {
  const stepped = t.steps_total > 1 && !t.done;
  const check = stepped
    ? `<button class="ring" style="--p:${t.steps_done / t.steps_total}" data-a="task-step" data-id="${t.id}" aria-label="Check off a step">${t.steps_done}/${t.steps_total}</button>`
    : `<button class="check ${t.done ? 'on' : ''}" data-a="task-toggle" data-id="${t.id}" aria-label="${t.done ? 'Mark not done' : 'Mark done'}">${t.done ? icon('check') : ''}</button>`;
  return `<div class="task ${t.done ? 'done' : ''}">${check}<button class="task-main" data-a="task-open" data-id="${t.id}"><span class="t-title">${esc(t.title)}</span><span class="chips">${taskChips(t)}</span></button>${toToday ? `<button class="icon-btn" data-a="task-today" data-id="${t.id}" aria-label="Move to today">${icon('left')}</button>` : ''}</div>`;
}

function addTaskField(k, project) {
  return `<div class="add">${icon('plus')}<input data-k="${k}" data-in="task-hint" data-enter="task-add" ${project ? `data-project="${project}"` : ''} placeholder="Add task" autocomplete="off" enterkeyhint="done"></div><div class="hint" data-hint="${k}"></div>`;
}

function upcomingGroups(list, { toToday = true } = {}) {
  const by = new Map();
  for (const t of list) { if (!by.has(t.day)) by.set(t.day, []); by.get(t.day).push(t); }
  return [...by].map(([d, ts]) => `<div class="day-group"><div class="day-head">${esc(dayLabel(d))}<span class="date">${d === S.today || d === LATER ? '' : longDate(d).split(', ')[1]}</span></div><div class="list">${ts.map((t) => taskRow(t, { toToday })).join('')}</div></div>`).join('');
}

function taskSheet(id) {
  let last = findTask(id);
  openSheet({
    title: '',
    body: () => {
      const t = findTask(id) || last;
      if (!t) return null;
      last = t;
      const set = (field) => `data-id="${t.id}" data-field="${field}"`;
      const isToday = t.day === S.today;
      return `
        <input class="title-input" data-k="t-title" data-in="task-set" ${set('title')} value="${esc(t.title)}">
        ${t.steps_total > 1 ? `<div class="inline" style="margin:4px 0 14px"><span class="chip">${t.steps_done}/${t.steps_total} steps · ${Math.round((t.done ? 1 : t.steps_done / t.steps_total) * 100)}%</span><button class="btn small" data-a="task-unstep" data-id="${t.id}">Undo a step</button><button class="btn small" data-a="task-step" data-id="${t.id}">Check a step</button></div>` : ''}
        <div class="field-row">
          <label class="field"><span>Due</span><input type="date" data-k="t-due" data-ch="task-set" ${set('due')} value="${t.due || ''}"></label>
          <label class="field"><span>at</span><input type="time" data-k="t-due-time" data-ch="task-set" ${set('due_time')} value="${t.due_time || ''}"></label>
        </div>
        <div class="field"><span>On the list for</span>
          <div class="inline"><input type="date" style="flex:1" data-k="t-day" data-ch="task-set" ${set('day')} value="${t.day === LATER ? '' : t.day}">
          ${!isToday ? `<button class="btn" data-a="task-today" data-id="${t.id}">Today</button>` : ''}
          ${t.day <= S.today && !t.done ? `<button class="btn" data-a="task-tomorrow" data-id="${t.id}">Tomorrow</button>` : ''}</div>
        </div>
        <label class="field"><span>Project</span>${projectSelect('t-project', t.project_id, `data-ch="task-set" ${set('project')}`)}</label>
        <div class="field-row">
          <label class="field"><span>Remind daily at</span><input type="time" data-k="t-remind" data-ch="task-set" ${set('remind_daily')} value="${t.remind_daily || ''}"></label>
          <label class="field"><span>Steps</span><input type="number" min="1" max="99" inputmode="numeric" data-k="t-steps" data-ch="task-set" ${set('steps')} value="${t.steps_total}"></label>
        </div>
        <label class="field"><span>Reward for finishing</span><input data-k="t-reward" data-in="task-set" ${set('reward')} value="${esc(t.reward)}" placeholder="play Minecraft, pizza, an episode of something…"></label>
        ${t.preview ? `<div class="preview">${icon('bell')}<span>${esc(t.preview)}</span></div>` : ''}
        <label class="field"><span>Notes</span><textarea rows="4" data-k="t-notes" data-in="task-set" ${set('notes')}>${esc(t.notes)}</textarea></label>
        <div class="sheet-actions">
          ${!t.done ? `<button class="btn small" data-a="task-move" data-id="${t.id}" data-d="-1">${icon('up')}</button><button class="btn small" data-a="task-move" data-id="${t.id}" data-d="1">${icon('down')}</button>` : ''}
          <div class="grow"></div>
          <button class="btn danger" data-a="task-delete" data-id="${t.id}">${icon('trash')} Delete</button>
        </div>`;
    },
  });
}

// ---------------------------------------------------------------------------------------
// Events

function eventsOn(day) {
  return S.events.filter((e) => e.date <= day && e.end_date >= day).sort((a, b) => (a.all_day === b.all_day ? a.start.localeCompare(b.start) : a.all_day ? -1 : 1));
}
const deadlinesOn = (day) => S.deadlines.filter((t) => t.due === day && !t.done);

function eventRow(e) {
  const now = new Date();
  const start = parseTs(e.start), end = e.end ? parseTs(e.end) : null;
  const past = e.all_day ? e.end_date < S.today : (end || start) <= now;
  const isNow = !e.all_day && start <= now && end && now < end;
  const style = e.color ? `style="--ec:${esc(e.color)}"` : '';
  return `<button class="ev ${past ? 'past' : ''} ${isNow ? 'now' : ''} ${e.done ? 'done' : ''}" ${style} data-a="event-open" data-id="${e.id}"><i class="stripe"></i><span class="ev-body"><span class="ev-title">${e.done ? icon('check', 'ok') : ''}${esc(e.title)}</span><span class="ev-time">${esc(e.label)}${e.location ? ' · ' + esc(e.location) : ''}${e.manual ? '' : ' · ' + esc(e.source)}</span></span></button>`;
}
function deadlineRow(t) {
  return `<button class="ev deadline" data-a="task-open" data-id="${t.id}"><i class="stripe"></i><span class="ev-body"><span class="ev-title">${icon('flag')}${esc(t.title)}</span><span class="ev-time">Due${t.due_time ? ' ' + fmtTime(t.due_time) : ''}${t.project_name ? ' · ' + esc(t.project_name) : ''}</span></span></button>`;
}
function dayItems(day) {
  return [...eventsOn(day).map(eventRow), ...deadlinesOn(day).map(deadlineRow)].join('');
}

const DISCORD = [['F', 'Weekday, date and time'], ['f', 'Date and time'], ['t', 'Time'], ['D', 'Date'], ['R', 'Relative']];

function zoneTimes(ts) {
  // [label, "8:00 PM", "Thu, Nov 12", tag]
  const mine = new Date(ts * 1000);
  return S.zones.map((z) => {
    try {
      const parts = new Intl.DateTimeFormat('en-US', { timeZone: z.tz, year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).formatToParts(mine);
      const g = (t) => parts.find((p) => p.type === t).value;
      const d = `${g('year')}-${g('month')}-${g('day')}`;
      const delta = diffDays(d, iso(mine));
      const abbr = new Intl.DateTimeFormat('en-US', { timeZone: z.tz, timeZoneName: 'short' }).formatToParts(mine).find((p) => p.type === 'timeZoneName')?.value || '';
      return { label: z.label, tz: z.tz, time: fmtTime(`${g('hour')}:${g('minute')}`), date: dayLabelAbs(d), tag: delta > 0 ? '+1 day' : delta < 0 ? '-1 day' : '', abbr };
    } catch { return { label: z.label, tz: z.tz, time: '?', date: '', tag: '', abbr: '' }; }
  });
}
const dayLabelAbs = (d) => { const x = parseDay(d); return `${DOW[x.getDay()]}, ${MONTHS[x.getMonth()].slice(0, 3)} ${x.getDate()}`; };

function eventSheet(id) {
  let last = findEvent(id);
  openSheet({
    title: '',
    body: () => {
      const e = findEvent(id) || last;
      if (!e) return null;
      last = e;
      const inp = e.input;
      const colors = `<div class="swatches"><button class="swatch default ${!e.color ? 'on' : ''}" data-a="event-color" data-id="${e.id}" data-c="" aria-label="Default"></button>${S.colors.map((c) => `<button class="swatch ${e.color === c ? 'on' : ''}" style="--c:${c}" data-a="event-color" data-id="${e.id}" data-c="${c}"></button>`).join('')}</div>`;
      const zones = zoneTimes(e.unix).map((z) => `<div class="zone-row"><span class="z-name"><span>${esc(z.label)}</span><span class="faint small">${esc(z.abbr)}</span></span><span class="z-time">${esc(z.time)}<div class="faint small">${esc(z.date)} ${z.tag ? `<span class="chip">${z.tag}</span>` : ''}</div></span></div>`).join('');
      const discord = `<div class="inline">${DISCORD.map(([c, l]) => `<button class="btn small" data-a="copy" data-text="${esc(`<t:${e.unix}:${c}>`)}">${l}</button>`).join('')}<button class="btn small" data-a="copy-zones" data-id="${e.id}">Text for every zone</button></div>`;
      const done = `<button class="btn" data-a="event-done" data-id="${e.id}" data-done="${e.done ? 0 : 1}">${icon('check')} ${e.done ? 'Mark as not done' : 'Mark as done'}</button>`;
      if (!e.manual) {
        return `<div class="title-input">${esc(e.title)}</div><p class="muted">${longDate(e.date)} · ${esc(e.label)}</p>${e.location ? `<p>${esc(e.location)}</p>` : ''}${e.notes ? `<p class="muted small">${esc(e.notes)}</p>` : ''}<p class="faint small">Synced from ${esc(e.source)}. Edit it there.</p><div class="field"><span>Color</span>${colors}</div><div class="field"><span>Copy for Discord</span>${discord}</div><div class="field"><span>Timezones</span><div>${zones}</div></div><div class="sheet-actions">${done}</div>`;
      }
      const f = (k) => `data-id="${e.id}" data-f="${k}"`;
      return `
        <input class="title-input" data-k="e-title" data-in="event-set" ${f('title')} value="${esc(inp.title)}">
        <div class="field-row">
          <label class="field"><span>Date</span><input type="date" data-k="e-date" data-ch="event-set" ${f('date')} value="${inp.date}"></label>
        </div>
        <label class="check-label"><input type="checkbox" data-ch="event-allday" data-id="${e.id}" ${e.all_day ? 'checked' : ''}> All day</label>
        ${e.all_day
          ? `<label class="field"><span>Until (optional)</span><input type="date" data-k="e-until" data-ch="event-set" ${f('end_date')} min="${inp.date}" value="${inp.end_date && inp.end_date > inp.date ? inp.end_date : ''}"></label>`
          : `<div class="field-row"><label class="field"><span>Start</span><input type="time" data-k="e-start" data-ch="event-set" ${f('start')} value="${inp.start || ''}"></label><label class="field"><span>End</span><input type="time" data-k="e-end" data-ch="event-set" ${f('end')} value="${inp.end || ''}"></label></div>`}
        <div class="field"><span>Color</span>${colors}</div>
        <label class="field"><span>Location</span><input data-k="e-loc" data-in="event-set" ${f('location')} value="${esc(inp.location)}" placeholder="Discord, YouTube, an address…"></label>
        <label class="field"><span>Notes</span><textarea rows="3" data-k="e-notes" data-in="event-set" ${f('notes')}>${esc(inp.notes)}</textarea></label>
        <div class="field"><span>Copy for Discord</span>${discord}</div>
        <div class="field"><span>Timezones</span><div>${zones}</div></div>
        <div class="sheet-actions">${done}<div class="grow"></div><button class="btn danger" data-a="event-delete" data-id="${e.id}">${icon('trash')} Delete</button></div>`;
    },
  });
}

function eventInputWith(e, field, value) {
  const i = { ...e.input };
  if (field === 'start') {
    // Moving the start keeps the length.
    if (i.start && i.end && value) {
      const mins = (hm) => { const [h, m] = hm.split(':').map(Number); return h * 60 + m; };
      const dur = mins(i.end) - mins(i.start);
      if (dur > 0) { const n = (mins(value) + dur) % 1440; i.end = `${pad(Math.floor(n / 60))}:${pad(n % 60)}`; }
    }
    i.start = value || null; i.end_date = null;
  } else if (field === 'end') { i.end = value || null; i.end_date = null; }
  else if (field === 'end_date') i.end_date = value || null;
  else i[field] = value;
  if (field === 'date' && e.all_day && i.end_date && i.end_date < value) i.end_date = null;
  if (field === 'date' && !e.all_day) i.end_date = null;
  return i;
}

function newEventSheet(day) {
  const draft = { title: '', date: day || S.today, all_day: false, start: '09:00', end: '10:00', end_date: '', location: '', notes: '' };
  openSheet({
    title: 'New event',
    body: () => `
      <input class="title-input" data-k="n-title" data-in="draft" data-f="title" value="${esc(draft.title)}" placeholder="Title" autofocus>
      <label class="field"><span>Date</span><input type="date" data-k="n-date" data-in="draft" data-f="date" value="${draft.date}"></label>
      <label class="check-label"><input type="checkbox" data-ch="draft-allday" ${draft.all_day ? 'checked' : ''}> All day</label>
      ${draft.all_day
        ? `<label class="field"><span>Until (optional)</span><input type="date" data-k="n-until" data-in="draft" data-f="end_date" value="${draft.end_date}"></label>`
        : `<div class="field-row"><label class="field"><span>Start</span><input type="time" data-k="n-start" data-in="draft" data-f="start" value="${draft.start}"></label><label class="field"><span>End</span><input type="time" data-k="n-end" data-in="draft" data-f="end" value="${draft.end}"></label></div>`}
      <label class="field"><span>Location</span><input data-k="n-loc" data-in="draft" data-f="location" value="${esc(draft.location)}"></label>
      <label class="field"><span>Notes</span><textarea rows="3" data-k="n-notes" data-in="draft" data-f="notes">${esc(draft.notes)}</textarea></label>
      <div class="sheet-actions"><div class="grow"></div><button class="btn primary" data-a="draft-save">Add event</button></div>`,
    draft,
  });
  setTimeout(() => $('[data-k="n-title"]')?.focus(), 250);
}

// ---------------------------------------------------------------------------------------
// Weekly routine (days count from Monday = 0)

const RDAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
const weekdayOf = (d) => (parseDay(d).getDay() + 6) % 7;
const blocksOn = (wd) => S.routine.filter((b) => b.weekday === wd);
const blockDays = (b) => [...new Set(S.routine.filter((x) => x.group === b.group).map((x) => x.weekday))];

function blockRow(b, live) {
  const n = new Date(), m = n.getHours() * 60 + n.getMinutes();
  const cls = !live ? '' : b.end_min <= m ? 'past' : b.start_min <= m ? 'now' : '';
  return `<button class="ev ${cls}" ${b.color ? `style="--ec:${esc(b.color)}"` : ''} data-a="block-open" data-id="${b.id}"><i class="stripe"></i><span class="ev-body"><span class="ev-title">${esc(b.title)}${cls === 'now' ? '<span class="chip good">Now</span>' : ''}</span>${b.detail ? `<span class="b-detail">${esc(b.detail)}</span>` : ''}<span class="ev-time">${esc(b.label)}</span></span></button>`;
}

function blockSheet(id) {
  let last = findBlock(id);
  openSheet({
    title: '',
    body: () => {
      const b = findBlock(id) || last;
      if (!b) return null;
      last = b;
      const days = blockDays(b), day = RDAYS[b.weekday], repeats = days.length > 1, all = repeats && UI.routineAll;
      const allLabel = days.length === 7 ? 'Every day' : days.join() === '0,1,2,3,4' ? 'Every weekday' : `All ${days.length} days`;
      const f = (k) => `data-id="${b.id}" data-f="${k}"`;
      return `
        <input class="title-input" data-k="b-title" data-in="block-set" ${f('title')} value="${esc(b.title)}">
        ${repeats ? `<div class="field"><span>Change it on</span><div><div class="seg"><button class="${all ? 'on' : ''}" data-a="block-scope" data-v="1">${allLabel}</button><button class="${all ? '' : 'on'}" data-a="block-scope" data-v="0">Just ${day}</button></div></div></div>` : ''}
        <div class="field-row"><label class="field"><span>Start</span><input type="time" data-k="b-start" data-ch="block-set" ${f('start')} value="${b.start}"></label><label class="field"><span>End</span><input type="time" data-k="b-end" data-ch="block-set" ${f('end')} value="${b.end}"></label></div>
        <label class="field"><span>What for on ${day}</span><textarea rows="2" data-k="b-detail" data-in="block-set" ${f('detail')}>${esc(b.detail)}</textarea></label>
        <div class="field"><span>Repeats on</span><div class="day-pick">${RDAYS.map((n, i) => `<button class="${days.includes(i) ? 'on' : ''} ${i === b.weekday ? 'own' : ''}" ${i === b.weekday ? 'disabled' : ''} data-a="block-day" data-id="${b.id}" data-day="${i}" data-on="${days.includes(i) ? 0 : 1}" aria-label="${n}">${n.slice(0, 2)}</button>`).join('')}</div></div>
        <div class="field"><span>Color</span><div class="swatches"><button class="swatch default ${!b.color ? 'on' : ''}" data-a="block-color" data-id="${b.id}" data-c="" aria-label="Default"></button>${S.colors.map((c) => `<button class="swatch ${b.color === c ? 'on' : ''}" style="--c:${c}" data-a="block-color" data-id="${b.id}" data-c="${c}"></button>`).join('')}</div></div>
        <div class="sheet-actions"><div class="grow"></div><button class="btn danger" data-a="block-delete" data-id="${b.id}">${icon('trash')} Delete ${all ? allLabel.toLowerCase() : repeats ? day : ''}</button></div>`;
    },
  });
}

function newBlockSheet(weekday) {
  const draft = { title: '', weekday, start: '09:00', end: '10:00', detail: '' };
  openSheet({
    title: `New block on ${RDAYS[weekday]}`,
    draft,
    body: () => `
      <input class="title-input" data-k="nb-title" data-in="draft" data-f="title" value="${esc(draft.title)}" placeholder="Name">
      <div class="field-row"><label class="field"><span>Start</span><input type="time" data-k="nb-start" data-in="draft" data-f="start" value="${draft.start}"></label><label class="field"><span>End</span><input type="time" data-k="nb-end" data-in="draft" data-f="end" value="${draft.end}"></label></div>
      <label class="field"><span>What for</span><textarea rows="2" data-k="nb-detail" data-in="draft" data-f="detail">${esc(draft.detail)}</textarea></label>
      <div class="sheet-actions"><div class="grow"></div><button class="btn primary" data-a="block-create">Add block</button></div>`,
  });
  setTimeout(() => $('[data-k="nb-title"]')?.focus(), 250);
}
const setBlock = (id, field, value) => {
  const b = findBlock(id);
  return op('routine.set', { id, field, value, all: UI.routineAll && !!b && blockDays(b).length > 1 });
};

// ---------------------------------------------------------------------------------------
// Habits & goals

function weekDots(h) {
  let out = '';
  for (let i = 6; i >= 0; i--) { const d = addDays(S.today, -i); out += `<i class="${h.checks.includes(d) ? 'on' : ''}"></i>`; }
  return `<span class="week-dots">${out}</span>`;
}
function habitRow(h) {
  const weekly = h.cadence === 'weekly';
  const on = weekly ? h.this_period >= h.target : h.checks.includes(S.today);
  const label = weekly ? `${h.this_period}/${h.target}` : on ? icon('check') : '';
  const streak = h.current ? `${h.current}${weekly ? 'w' : 'd'}` : '';
  return `<div class="habit" style="--hc:${esc(h.color)}"><button class="h-check ${on ? 'on' : ''}" data-a="habit-toggle" data-id="${h.id}" data-day="${S.today}">${label}</button><button class="h-main" data-a="habit-open" data-id="${h.id}"><span>${esc(h.name)}</span>${weekDots(h)}</button><span class="streak">${streak}</span></div>`;
}
function goalRow(g, { input = true } = {}) {
  const paceCls = { Done: 'good', Ahead: 'good', 'On track': '', Behind: 'warn', Overdue: 'bad' }[g.pace] ?? '';
  const foot = [];
  if (g.deadline) foot.push(`by ${dayLabel(g.deadline)}`);
  if (g.days_left !== null && g.days_left >= 0 && g.pace !== 'Done') foot.push(`${g.days_left} days left`);
  if (g.per_week) foot.push(`${g.per_week}${g.unit ? ' ' + esc(g.unit) : ''}/week needed`);
  return `<div class="goal"><div class="goal-top"><b>${esc(g.title)}</b>${g.pace ? `<span class="chip ${paceCls}">${g.pace}</span>` : ''}${input ? `<button class="icon-btn" data-a="goal-open" data-id="${g.id}">${icon('pencil')}</button>` : ''}</div><div class="bar"><i style="width:${g.percent}%"></i></div><div class="goal-foot"><span>${g.current_fmt} / ${g.target_fmt}${g.unit ? ' ' + esc(g.unit) : ''} · ${g.percent}%</span>${foot.map((x) => `<span>${x}</span>`).join('')}${input ? `<input data-k="g-cur-${g.id}" data-enter="goal-current" data-id="${g.id}" inputmode="decimal" placeholder="New value" enterkeyhint="done">` : ''}</div></div>`;
}

function habitSheet(id) {
  openSheet({
    title: () => esc(findHabit(id)?.name || 'Habit'),
    body: () => {
      const h = findHabit(id);
      if (!h) return null;
      const set = new Set(h.checks);
      const start = addDays(weekStart(S.today), -7 * 25);
      let cells = '';
      // Newest week first (the grid is right-to-left so the latest week is visible).
      for (let w = 25; w >= 0; w--) {
        for (let d = 0; d < 7; d++) {
          const day = addDays(start, w * 7 + d);
          cells += `<button class="${set.has(day) ? 'on' : ''} ${day > S.today ? 'future' : ''} ${day === S.today ? 'today' : ''}" style="grid-row:${d + 1}" data-a="habit-toggle" data-id="${h.id}" data-day="${day}" aria-label="${day}"></button>`;
        }
      }
      const unit = h.cadence === 'weekly' ? 'weeks' : 'days';
      return `
        <div style="--hc:${esc(h.color)}">
          <div class="stats" style="margin-bottom:14px"><div class="stat"><b>${h.current}</b><span>current ${unit}</span></div><div class="stat"><b>${h.best}</b><span>best</span></div><div class="stat"><b>${h.rate}%</b><span>${h.cadence === 'weekly' ? 'last 4 weeks' : 'last 30 days'}</span></div></div>
          <div class="heat" data-scroll="heat">${cells}</div>
        </div>
        <div class="section-title">Edit</div>
        ${habitForm(h)}
        <div class="sheet-actions">
          <button class="btn" data-a="habit-archive" data-id="${h.id}" data-v="${h.archived ? 0 : 1}">${h.archived ? 'Unarchive' : 'Archive'}</button>
          <div class="grow"></div>
          <button class="btn danger" data-a="habit-delete" data-id="${h.id}">${icon('trash')} Delete</button>
        </div>`;
    },
  });
}
function habitForm(h) {
  const id = h ? h.id : 'new';
  const v = h || HABIT_DRAFT;
  return `
    <label class="field"><span>Name</span><input data-k="h-name-${id}" data-in="habit-field" data-id="${id}" data-f="name" value="${esc(v.name)}"></label>
    <div class="field"><span>How often</span><div class="inline"><div class="seg">
      <button class="${v.cadence !== 'weekly' ? 'on' : ''}" data-a="habit-field" data-id="${id}" data-f="cadence" data-v="daily">Daily</button>
      <button class="${v.cadence === 'weekly' ? 'on' : ''}" data-a="habit-field" data-id="${id}" data-f="cadence" data-v="weekly">Times a week</button>
    </div>${v.cadence === 'weekly' ? `<input type="number" min="1" max="7" style="width:80px" inputmode="numeric" data-k="h-target-${id}" data-ch="habit-field" data-id="${id}" data-f="target" value="${v.target}">` : ''}</div></div>
    <div class="field"><span>Color</span><div class="swatches">${S.colors.map((c) => `<button class="swatch ${v.color === c ? 'on' : ''}" style="--c:${c}" data-a="habit-field" data-id="${id}" data-f="color" data-v="${c}"></button>`).join('')}</div></div>`;
}
let HABIT_DRAFT = null;
function newHabitSheet() {
  HABIT_DRAFT = { name: '', cadence: 'daily', target: 1, color: S.colors[1] };
  openSheet({ title: 'New habit', body: () => `${habitForm(null)}<div class="sheet-actions"><div class="grow"></div><button class="btn primary" data-a="habit-create">Add habit</button></div>` });
}

let GOAL_DRAFT = null;
function goalSheet(id) {
  const g = id ? findGoal(id) : null;
  GOAL_DRAFT = g ? { title: g.title, unit: g.unit, start: g.start, current: g.current, target: g.target, deadline: g.deadline || '', project_id: g.project_id } : { title: '', unit: '', start: 0, current: 0, target: 100, deadline: '', project_id: null };
  openSheet({
    title: g ? 'Edit goal' : 'New goal',
    body: () => {
      const d = GOAL_DRAFT;
      const num = (k, label) => `<label class="field"><span>${label}</span><input inputmode="decimal" data-k="gd-${k}" data-in="goal-draft" data-f="${k}" value="${esc(d[k])}"></label>`;
      return `
        <label class="field"><span>Title</span><input data-k="gd-title" data-in="goal-draft" data-f="title" value="${esc(d.title)}"></label>
        <div class="field-row">${num('start', 'Start')}${num('current', 'Current')}${num('target', 'Target')}</div>
        <div class="field-row"><label class="field"><span>Unit</span><input data-k="gd-unit" data-in="goal-draft" data-f="unit" value="${esc(d.unit)}" placeholder="subs, $, videos…"></label>
        <label class="field"><span>Deadline</span><input type="date" data-k="gd-deadline" data-in="goal-draft" data-f="deadline" value="${d.deadline || ''}"></label></div>
        <label class="field"><span>Project</span>${projectSelect('gd-project', d.project_id, 'data-ch="goal-draft-project"')}</label>
        <div class="sheet-actions">${g ? `<button class="btn danger" data-a="goal-delete" data-id="${g.id}">${icon('trash')} Delete</button>` : ''}<div class="grow"></div><button class="btn primary" data-a="goal-save" data-id="${g ? g.id : ''}">${g ? 'Save' : 'Add goal'}</button></div>`;
    },
  });
}

// ---------------------------------------------------------------------------------------
// Projects

const STATUSES = [['active', 'Active'], ['planned', 'Planned'], ['paused', 'Paused'], ['idea', 'Idea'], ['done', 'Done']];
const statusLabel = (s) => (STATUSES.find(([k]) => k === s) || [s, s])[1];

function projectRow(p) {
  const total = p.tasks_open + p.tasks_done;
  return `<button class="proj" data-a="project-open" data-id="${p.id}"><span class="proj-top"><i class="dot" style="background:${esc(p.color)}"></i><b>${esc(p.name)}</b><span class="chip">${statusLabel(p.status)}</span></span>${p.next_action ? `<span class="next">→ ${esc(p.next_action)}</span>` : ''}${p.description ? `<span class="desc">${esc(p.description)}</span>` : ''}<span class="bar" style="--c:${esc(p.color)}"><i style="width:${p.percent}%"></i></span><span class="faint small">${p.percent}%${total ? ` · ${p.tasks_done}/${total} tasks` : ''}${p.notes ? ` · ${p.notes} notes` : ''}${p.from_tasks ? ' · auto' : ''}</span></button>`;
}

async function projectSheet(id) {
  PROJECT_TASKS = null;
  openSheet({
    title: () => esc(findProject(id)?.name || 'Project'),
    full: true,
    onClose: () => { PROJECT_TASKS = null; },
    body: () => {
      const p = findProject(id);
      if (!p) return null;
      const set = (f) => `data-id="${p.id}" data-f="${f}"`;
      const tasks = PROJECT_TASKS === null ? '<div class="empty">Loading…</div>' : PROJECT_TASKS.length ? `<div class="list">${PROJECT_TASKS.map((t) => taskRow(t)).join('')}</div>` : '<div class="empty">No tasks yet</div>';
      const notes = S.notes.filter((n) => n.project_id === p.id);
      return `
        <input class="title-input" data-k="p-name" data-in="project-set" ${set('name')} value="${esc(p.name)}">
        <div class="field"><span>Status</span><div class="seg">${STATUSES.map(([k, l]) => `<button class="${p.status === k ? 'on' : ''}" data-a="project-status" data-id="${p.id}" data-v="${k}">${l}</button>`).join('')}</div></div>
        <label class="field"><span>Next action</span><input data-k="p-next" data-in="project-set" ${set('next_action')} value="${esc(p.next_action)}"></label>
        <label class="field"><span>Description</span><textarea rows="3" data-k="p-desc" data-in="project-set" ${set('description')}>${esc(p.description)}</textarea></label>
        <div class="field"><span>Progress · ${p.percent}%</span>
          <div class="seg" style="margin-bottom:8px"><button class="${!p.from_tasks ? 'on' : ''}" data-a="project-mode" data-id="${p.id}" data-v="0">Manual</button><button class="${p.from_tasks ? 'on' : ''}" data-a="project-mode" data-id="${p.id}" data-v="1">From tasks</button></div>
          ${p.from_tasks ? `<div class="bar" style="--c:${esc(p.color)}"><i style="width:${p.percent}%"></i></div>` : `<input type="range" min="0" max="100" step="5" data-k="p-progress" data-ch="project-progress" data-id="${p.id}" value="${p.progress}" style="accent-color:${esc(p.color)};padding:0;border:0;background:none">`}
        </div>
        <div class="field"><span>Color</span><div class="swatches">${S.colors.map((c) => `<button class="swatch ${p.color === c ? 'on' : ''}" style="--c:${c}" data-a="project-color" data-id="${p.id}" data-v="${c}"></button>`).join('')}</div></div>
        <div class="section-title">Tasks</div>
        ${addTaskField('p-add', p.id)}
        ${tasks}
        ${notes.length ? `<div class="section-title">Notes</div><div class="list">${notes.map(noteRow).join('')}</div>` : ''}
        <div class="sheet-actions" style="margin-top:18px"><div class="grow"></div><button class="btn danger" data-a="project-delete" data-id="${p.id}">${icon('trash')} Delete project</button></div>`;
    },
  });
  await refreshProjectTasks(id);
}
async function refreshProjectTasks(id) {
  const r = await op('project.tasks', { id });
  if (r && SHEET) { PROJECT_TASKS = r.result; renderSheet(); }
}

function newProjectSheet() {
  openSheet({ title: 'New project', body: () => `<label class="field"><span>Name</span><input data-k="np-name" data-enter="project-create" placeholder="Hardcore Survival S4" enterkeyhint="done"></label><div class="sheet-actions"><div class="grow"></div><button class="btn primary" data-a="project-create">Add project</button></div>` });
  setTimeout(() => $('[data-k="np-name"]')?.focus(), 250);
}

// ---------------------------------------------------------------------------------------
// Notes

function noteRow(n) {
  return `<button class="note-row" data-a="note-open" data-id="${n.id}"><span class="n-top">${n.pinned ? icon('pin') : ''}<b>${esc(n.title)}</b><span class="faint small">${esc(n.ago)}</span></span>${n.snippet ? `<span class="snip">${esc(n.snippet)}</span>` : ''}${n.project_name ? `<span class="chips"><span class="chip"><i class="dot" style="background:${esc(n.project_color || 'var(--accent)')}"></i>${esc(n.project_name)}</span></span>` : ''}</button>`;
}

function noteSheet(id, editing = false) {
  let mode = editing ? 'edit' : 'view';
  let last = findNote(id);
  openSheet({
    full: true,
    title: () => `<div class="seg"><button class="${mode === 'view' ? 'on' : ''}" data-a="note-mode" data-v="view">Preview</button><button class="${mode === 'edit' ? 'on' : ''}" data-a="note-mode" data-v="edit">Edit</button></div>`,
    setMode: (m) => { mode = m; },
    onClose: () => { op('note.delete_if_empty', { id }); },
    body: () => {
      const n = findNote(id) || last;
      if (!n) return null;
      last = n;
      const head = `<div class="inline" style="margin-bottom:10px"><button class="btn small" data-a="note-pin" data-id="${n.id}" data-v="${n.pinned ? 0 : 1}">${icon('pin')} ${n.pinned ? 'Unpin' : 'Pin'}</button>${projectSelect('n-project', n.project_id, `data-ch="note-project" data-id="${n.id}" style="flex:1;width:auto"`)}<button class="icon-btn" data-a="note-delete" data-id="${n.id}" aria-label="Delete">${icon('trash')}</button></div>`;
      if (mode === 'edit') return `${head}<textarea class="note-editor" data-k="n-body" data-in="note-body" data-id="${n.id}" placeholder="Write in Markdown. - [ ] makes a checkbox.">${esc(n.body)}</textarea>`;
      return `${head}<div class="md" data-note="${n.id}">${n.html || '<p class="faint">Empty note</p>'}</div>`;
    },
  });
}

// ---------------------------------------------------------------------------------------
// Screens

const SCREENS = {
  home() {
    const t = S.today_tasks;
    const open = t.filter((x) => !x.done), done = t.filter((x) => x.done);
    let agenda = '';
    for (let i = 0; i < 7; i++) {
      const d = addDays(S.today, i);
      const items = dayItems(d);
      if (items) agenda += `<div class="day-head">${esc(dayLabel(d))}<span class="date">${i > 1 ? '' : longDate(d).split(', ')[1]}</span></div><div class="list">${items}</div>`;
    }
    const habits = S.habits.filter((h) => !h.archived);
    const goals = S.goals.filter((g) => g.pace !== 'Done');
    const projects = S.projects.filter((p) => ['active', 'planned', 'paused'].includes(p.status));
    const notes = [...S.notes].sort((a, b) => (b.pinned - a.pinned) || b.updated.localeCompare(a.updated)).slice(0, 4);
    const card = (ic, title, view, body) => `<section class="card"><div class="card-head">${icon(ic)}<h2>${title}</h2>${view ? `<button class="more" data-a="go" data-v="${view}">Open</button>` : ''}</div>${body}</section>`;
    return `
      <div class="screen-head"><div><h1>${longDate(S.today)}</h1><div class="sub">${open.length ? `${open.length} open · ${done.length} done` : done.length ? 'All done for today' : 'Nothing planned yet'}</div></div></div>
      ${card('tasks', 'Today', 'tasks', `${addTaskField('home-add')}<div class="list">${open.map((x) => taskRow(x)).join('')}${done.map((x) => taskRow(x)).join('')}</div>`)}
      ${S.routine.length ? card('routine', 'Routine', 'routine', `<div class="list">${blocksOn(weekdayOf(S.today)).map((b) => blockRow(b, true)).join('') || `<div class="empty">Nothing on ${RDAYS[weekdayOf(S.today)]}</div>`}</div>`) : ''}
      ${card('calendar', 'Upcoming', 'calendar', agenda || '<div class="empty">Nothing in the next 7 days</div>')}
      ${habits.length ? card('habits', 'Habits', 'habits', `<div class="list">${habits.map(habitRow).join('')}</div>`) : ''}
      ${goals.length ? card('flag', 'Goals', 'habits', `<div class="list">${goals.map((g) => goalRow(g, { input: false })).join('')}</div>`) : ''}
      ${projects.length ? card('projects', 'Projects', 'projects', `<div class="list">${projects.slice(0, 5).map(projectRow).join('')}</div>`) : ''}
      ${card('notes', 'Notes', 'notes', notes.length ? `<div class="list">${notes.map(noteRow).join('')}</div>` : '<div class="empty">No notes</div>')}
      <button class="fab" data-a="quick-add" aria-label="Quick add">${icon('plus')}</button>`;
  },

  tasks() {
    const open = S.today_tasks.filter((x) => !x.done), done = S.today_tasks.filter((x) => x.done);
    return `
      <div class="screen-head"><h1>Tasks</h1></div>
      <div class="section-title">Today</div>
      ${addTaskField('tasks-add')}
      <div class="list">${open.map((x) => taskRow(x)).join('') || '<div class="empty">Nothing left for today</div>'}</div>
      ${done.length ? `<button class="btn small" style="margin:8px 0" data-a="toggle-done">${UI.showDone ? 'Hide' : 'Show'} done (${done.length})</button>${UI.showDone ? `<div class="list">${done.map((x) => taskRow(x)).join('')}</div>` : ''}` : ''}
      <div class="section-title">Upcoming</div>
      ${S.upcoming.length ? upcomingGroups(S.upcoming) : '<div class="empty">Nothing scheduled after today</div>'}`;
  },

  calendar() {
    const seg = `<div class="seg"><button class="${UI.calMode === 'agenda' ? 'on' : ''}" data-a="cal-mode" data-v="agenda">Agenda</button><button class="${UI.calMode === 'month' ? 'on' : ''}" data-a="cal-mode" data-v="month">Month</button></div>`;
    let body = '';
    if (UI.calMode === 'agenda') {
      for (let i = 0; i < UI.agendaDays; i++) {
        const d = addDays(S.today, i);
        body += `<div class="day-head">${esc(dayLabel(d))}<span class="date">${longDate(d).split(', ')[1]}</span><button class="icon-btn" data-a="event-new" data-day="${d}" aria-label="Add event">${icon('plus')}</button></div><div class="list">${dayItems(d) || '<div class="empty">Free</div>'}</div>`;
      }
      body += `<div class="inline" style="margin-top:12px"><div class="seg"><button class="${UI.agendaDays === 7 ? 'on' : ''}" data-a="agenda-days" data-v="7">7 days</button><button class="${UI.agendaDays === 14 ? 'on' : ''}" data-a="agenda-days" data-v="14">14 days</button></div></div>`;
    } else {
      const first = UI.calMonth || S.today.slice(0, 8) + '01';
      const x = parseDay(first);
      const gStart = weekStart(first);
      const sel = UI.calDay || S.today;
      let cells = ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'].map((w) => `<span class="dow">${w}</span>`).join('');
      for (let i = 0; i < 42; i++) {
        const d = addDays(gStart, i);
        const evs = eventsOn(d), dls = deadlinesOn(d);
        const dots = [...evs.slice(0, 3).map((e) => `<i style="--c:${esc(e.color || 'var(--accent)')}"></i>`), ...dls.slice(0, Math.max(0, 3 - evs.length)).map(() => '<i style="--c:var(--warn)"></i>')].join('');
        cells += `<button class="mday ${parseDay(d).getMonth() !== x.getMonth() ? 'other' : ''} ${d === S.today ? 'today' : ''} ${d === sel ? 'sel' : ''}" data-a="cal-day" data-day="${d}"><span class="num">${parseDay(d).getDate()}</span><span class="dots">${dots}</span></button>`;
      }
      body = `
        <div class="month-head"><h2>${MONTHS[x.getMonth()]} ${x.getFullYear()}</h2><button class="btn small" data-a="cal-today">Today</button><button class="icon-btn" data-a="cal-month" data-d="-1">${icon('left')}</button><button class="icon-btn" data-a="cal-month" data-d="1">${icon('right')}</button></div>
        <div class="month">${cells}</div>
        <div class="day-head">${esc(dayLabel(sel))}<span class="date">${longDate(sel).split(', ')[1]}</span><button class="icon-btn" data-a="event-new" data-day="${sel}">${icon('plus')}</button></div>
        <div class="list">${dayItems(sel) || '<div class="empty">Nothing on this day</div>'}</div>`;
    }
    return `<div class="screen-head"><h1>Calendar</h1><div class="grow"></div>${seg}</div>${body}<button class="fab" data-a="event-new" data-day="${UI.calMode === 'month' ? UI.calDay || S.today : S.today}" aria-label="New event">${icon('plus')}</button>`;
  },

  notes() {
    const q = UI.notesQuery.trim().toLowerCase();
    const list = S.notes.filter((n) => !q || n.body.toLowerCase().includes(q) || (n.project_name || '').toLowerCase().includes(q));
    const pinned = list.filter((n) => n.pinned), rest = list.filter((n) => !n.pinned);
    return `
      <div class="screen-head"><h1>Notes</h1></div>
      <div class="add">${icon('search')}<input data-k="notes-q" data-in="notes-q" value="${esc(UI.notesQuery)}" placeholder="Search notes" autocomplete="off"></div>
      ${pinned.length ? `<div class="section-title">Pinned</div><div class="card"><div class="list">${pinned.map(noteRow).join('')}</div></div>` : ''}
      ${rest.length ? `${pinned.length ? '<div class="section-title">Others</div>' : ''}<div class="card"><div class="list">${rest.map(noteRow).join('')}</div></div>` : ''}
      ${!list.length ? '<div class="empty">No notes</div>' : ''}
      <button class="fab" data-a="note-new" aria-label="New note">${icon('plus')}</button>`;
  },

  more() {
    const item = (v, ic, label) => `<button data-a="go" data-v="${v}">${icon(ic)}<span>${label}</span>${icon('chev', 'chev')}</button>`;
    return `<div class="screen-head"><h1>More</h1></div><div class="card menu">${item('routine', 'routine', 'Routine')}${item('habits', 'habits', 'Habits & goals')}${item('projects', 'projects', 'Projects')}${item('assistant', 'sparkle', 'Assistant')}${item('zones', 'globe', 'Timezones')}${item('settings', 'settings', 'Settings')}</div>`;
  },

  routine() {
    const today = weekdayOf(S.today), day = UI.routineDay ?? today;
    const blocks = blocksOn(day);
    return `
      <div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Routine</h1><div class="grow"></div><button class="btn small" data-a="routine-reset">Reset</button></div>
      <div class="day-pick tabs">${RDAYS.map((n, i) => `<button class="${i === day ? 'on' : ''} ${i === today ? 'own' : ''}" data-a="routine-day" data-v="${i}" aria-label="${n}">${n.slice(0, 3)}</button>`).join('')}</div>
      <div class="card"><div class="list">${blocks.map((b) => blockRow(b, day === today)).join('') || `<div class="empty">Nothing on ${RDAYS[day]}</div>`}</div></div>
      <button class="fab" data-a="block-new" data-day="${day}" aria-label="New block">${icon('plus')}</button>`;
  },

  habits() {
    const active = S.habits.filter((h) => !h.archived), archived = S.habits.filter((h) => h.archived);
    return `
      <div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Habits & goals</h1></div>
      <div class="section-title">Habits<div class="grow"></div><button class="btn small" data-a="habit-new">${icon('plus')} Habit</button></div>
      <div class="card"><div class="list">${active.map(habitRow).join('') || '<div class="empty">No habits yet</div>'}</div></div>
      ${archived.length ? `<button class="btn small" data-a="toggle-archived">${UI.showArchived ? 'Hide' : 'Show'} archived (${archived.length})</button>${UI.showArchived ? `<div class="card" style="margin-top:8px"><div class="list">${archived.map(habitRow).join('')}</div></div>` : ''}` : ''}
      <div class="section-title">Goals<div class="grow"></div><button class="btn small" data-a="goal-new">${icon('plus')} Goal</button></div>
      <div class="card"><div class="list">${S.goals.map((g) => goalRow(g)).join('') || '<div class="empty">No goals yet</div>'}</div></div>`;
  },

  projects() {
    const f = UI.projFilter;
    const tabs = [['all', 'All'], ...STATUSES].map(([k, l]) => `<button class="${f === k ? 'on' : ''}" data-a="proj-filter" data-v="${k}">${l}</button>`).join('');
    const groups = STATUSES.filter(([k]) => f === 'all' || f === k).map(([k, l]) => {
      const ps = S.projects.filter((p) => p.status === k);
      if (!ps.length) return '';
      if (k === 'done' && f === 'all' && !UI.showDoneProjects) return `<div class="section-title">${l} (${ps.length})<div class="grow"></div><button class="btn small" data-a="toggle-done-projects">Show</button></div>`;
      return `<div class="section-title">${l}</div><div class="card"><div class="list">${ps.map(projectRow).join('')}</div></div>`;
    }).join('');
    return `<div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Projects</h1><div class="grow"></div><button class="btn small" data-a="project-new">${icon('plus')} Project</button></div><div class="tabs-scroll">${tabs}</div>${groups || '<div class="empty">No projects</div>'}`;
  },

  zones() {
    const now = Math.floor(Date.now() / 1000);
    const rows = zoneTimes(now).map((z, i) => `<div class="zone-row"><span class="z-name"><span>${esc(z.label)}</span><span class="faint small">${esc(z.tz)} · ${esc(z.abbr)}</span></span><span class="z-time">${esc(z.time)}<div class="faint small">${esc(z.date)} ${z.tag ? `<span class="chip">${z.tag}</span>` : ''}</div></span><button class="icon-btn" data-a="zone-remove" data-i="${i}">${icon('trash')}</button></div>`).join('');
    let names = [];
    try { names = Intl.supportedValuesOf('timeZone'); } catch {}
    return `
      <div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Timezones</h1></div>
      <div class="card">${rows || '<div class="empty">No zones</div>'}</div>
      <div class="section-title">Add a zone</div>
      <div class="card">
        <div class="field-row"><label class="field"><span>Name</span><input data-k="z-label" placeholder="Alex"></label><label class="field"><span>Zone</span><input data-k="z-tz" list="tz-names" placeholder="Europe/London" autocapitalize="off" autocomplete="off"></label></div>
        <datalist id="tz-names">${names.map((n) => `<option value="${n}">`).join('')}</datalist>
        <div class="sheet-actions"><div class="grow"></div><button class="btn primary" data-a="zone-add">Add</button></div>
      </div>`;
  },

  assistant() {
    if (!AI) return `<div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Assistant</h1></div><div class="empty">Loading…</div>`;
    if (!AI.has_key) return `<div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Assistant</h1></div><div class="card"><p>Add your Anthropic API key in Command Center on your PC (Settings → Assistant), then come back.</p></div>`;
    const items = AI.items.map((it, n) => {
      if (it.kind === 'user') return `<div class="msg user">${esc(it.text)}</div>`;
      if (it.kind === 'assistant') return it.text ? `<div class="msg assistant">${esc(it.text)}</div>` : '';
      if (it.kind === 'notice') return `<div class="msg notice ${it.error ? 'error' : ''}">${esc(it.text)}</div>`;
      const pending = it.changes.some((c) => c.status === 'pending');
      return `<div class="proposal"><b>${esc(it.summary)}</b>${it.changes.map((c, i) => `<div class="change"><span>${esc(c.text)}</span>${c.reason ? `<span class="reason">${esc(c.reason)}</span>` : ''}${c.status === 'pending' ? `<div class="inline"><button class="btn small primary" data-a="ai-decide" data-item="${n}" data-idx="${i}" data-apply="1">Apply</button><button class="btn small" data-a="ai-decide" data-item="${n}" data-idx="${i}" data-apply="0">Skip</button></div>` : `<span class="chip ${c.status === 'applied' ? 'good' : c.status === 'failed' ? 'bad' : ''}">${{ applied: 'Applied', skipped: 'Skipped', failed: 'Failed' }[c.status]}${c.detail && c.status === 'failed' ? ': ' + esc(c.detail) : ''}</span>`}</div>`).join('')}${pending && it.changes.length > 1 ? `<div class="sheet-actions"><button class="btn small primary" data-a="ai-decide" data-item="${n}" data-apply="1">Apply all</button><button class="btn small" data-a="ai-decide" data-item="${n}" data-apply="0">Skip all</button></div>` : ''}</div>`;
    }).join('');
    return `
      <div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Assistant</h1><div class="grow"></div>${AI.items.length ? '<button class="btn small" data-a="ai-new">New chat</button>' : ''}</div>
      <div class="thread">${items || '<div class="empty">Ask about your schedule, or have it plan your week. Changes it suggests wait for your OK.</div>'}
        ${AI.busy ? `<div class="activity">${esc(AI.activity || 'Working')}…</div>` : ''}
        ${AI.can_retry && !AI.busy ? '<div><button class="btn small" data-a="ai-retry">Retry</button></div>' : ''}
      </div>
      <div class="composer"><textarea rows="1" data-k="ai-input" data-enter="ai-send" placeholder="Message" enterkeyhint="send"></textarea>${AI.busy ? `<button class="icon-btn" data-a="ai-stop" aria-label="Stop">${icon('stop')}</button>` : `<button class="icon-btn" data-a="ai-send" aria-label="Send">${icon('send')}</button>`}</div>`;
  },

  settings() {
    const pick = store.get('cc.theme', 'pc');
    const seg = [['pc', 'Same as PC'], ['dark', 'Dark'], ['light', 'Light'], ['plum', 'Plum']].map(([k, l]) => `<button class="${pick === k ? 'on' : ''}" data-a="theme" data-v="${k}">${l}</button>`).join('');
    return `
      <div class="screen-head"><button class="icon-btn" data-a="go" data-v="more">${icon('left')}</button><h1>Settings</h1></div>
      <div class="card"><div class="field"><span>Theme on this phone</span><div class="seg">${seg}</div></div></div>
      <div class="card"><div class="field"><span>Connected to</span><span class="mono">${esc(location.host)}</span></div><div class="sheet-actions">${window.CCApp ? '<button class="btn" data-a="change-pc">Change PC</button>' : ''}<button class="btn danger" data-a="unpair">Unpair this phone</button></div></div>
      ${window.CCApp ? '' : `<div class="card"><div class="field"><span>Android app</span><span class="muted small">Opens Command Center full-screen, without the browser.</span></div><div class="sheet-actions"><a class="btn primary" href="${APK_URL}">Download the app</a></div></div>`}
      <p class="faint small" style="padding:0 4px">Reminders go off on your PC. The clock format, colors and data come from Command Center there.</p>`;
  },
};

// ---------------------------------------------------------------------------------------
// Quick add (the + on Today)

function quickAddSheet() {
  openSheet({
    title: 'Quick add',
    body: () => `<div class="add">${icon('plus')}<input data-k="qa" data-in="qa-hint" data-enter="qa-add" placeholder="Task, e Event @fri 9-10, n Note" autocomplete="off" enterkeyhint="done"></div><div class="hint" data-hint="qa"></div>
      <p class="faint small">!fri due · @tomorrow day · #project · x3 steps · e event · n note</p>`,
  });
  setTimeout(() => $('[data-k="qa"]')?.focus(), 250);
}

// ---------------------------------------------------------------------------------------
// Event wiring

const ACTIONS = {
  go: (el) => go(el.dataset.v),
  'sheet-close': () => closeSheet(),
  'toast-undo': () => { const u = toast.undo; $('#toast-root').innerHTML = ''; toast.undo = null; if (u) u(); },
  copy: (el) => copyText(el.dataset.text),
  'quick-add': () => quickAddSheet(),

  'task-toggle': (el) => { const t = findTask(+el.dataset.id); op('task.done', { id: +el.dataset.id, done: !(t && t.done) }); },
  'task-step': (el) => op('task.step', { id: +el.dataset.id, delta: 1 }),
  'task-unstep': (el) => op('task.step', { id: +el.dataset.id, delta: -1 }),
  'task-open': (el) => taskSheet(+el.dataset.id),
  'task-today': (el) => op('task.set', { id: +el.dataset.id, field: 'day', value: S.today }).then((r) => r && !SHEET && toast('Moved to today')),
  'task-tomorrow': (el) => op('task.set', { id: +el.dataset.id, field: 'day', value: addDays(S.today, 1) }),
  'task-move': (el) => op('task.move', { id: +el.dataset.id, delta: +el.dataset.d }),
  'task-delete': (el) => { closeSheet(); op('task.delete', { id: +el.dataset.id }); },
  'toggle-done': () => { UI.showDone = !UI.showDone; render(); },

  'cal-mode': (el) => { UI.calMode = el.dataset.v; store.set('cc.cal', UI.calMode); if (UI.calMode === 'month' && !UI.calMonth) UI.calMonth = S.today.slice(0, 8) + '01'; render(); load(); },
  'cal-month': (el) => {
    const x = parseDay(UI.calMonth || S.today.slice(0, 8) + '01');
    x.setMonth(x.getMonth() + +el.dataset.d);
    UI.calMonth = iso(x); UI.calDay = UI.calMonth;
    render(); load();
  },
  'cal-today': () => { UI.calMonth = S.today.slice(0, 8) + '01'; UI.calDay = S.today; render(); load(); },
  'cal-day': (el) => { UI.calDay = el.dataset.day; render(); },
  'agenda-days': (el) => { UI.agendaDays = +el.dataset.v; render(); },
  'event-open': (el) => eventSheet(+el.dataset.id),
  'event-new': (el) => newEventSheet(el.dataset.day),
  'event-color': (el) => op('event.color', { id: +el.dataset.id, color: el.dataset.c || null }),
  'event-done': (el) => op('event.done', { id: +el.dataset.id, done: el.dataset.done === '1' }),
  'event-delete': (el) => { closeSheet(); op('event.delete', { id: +el.dataset.id }); },
  'copy-zones': (el) => {
    const e = findEvent(+el.dataset.id);
    const mine = `${dayLabelAbs(e.date)} ${e.all_day ? 'All day' : fmtTime(e.input.start)} (my time)`;
    const lines = [mine, ...zoneTimes(e.unix).map((z) => `${z.label}: ${z.date} ${z.time}`)];
    copyText(lines.join('\n'));
  },
  'draft-save': async () => {
    const d = SHEET.draft;
    if (!d.title.trim()) { toast('An event needs a title', true); return; }
    const args = { title: d.title, date: d.date, start: d.all_day ? null : d.start || null, end: d.all_day ? null : d.end || null, end_date: d.all_day ? d.end_date || null : null, location: d.location, notes: d.notes };
    const r = await op('event.add', args);
    if (r) { closeSheet(); toast('Event added'); }
  },

  'routine-day': (el) => { UI.routineDay = +el.dataset.v; render(); },
  'routine-reset': () => op('routine.reset'),
  'block-open': (el) => blockSheet(+el.dataset.id),
  'block-new': (el) => newBlockSheet(+el.dataset.day),
  'block-create': async () => {
    const d = SHEET.draft;
    if (!d.title.trim()) { toast('Give it a name', true); return; }
    if (await op('routine.add', d)) closeSheet();
  },
  'block-scope': (el) => { flushPending(); UI.routineAll = el.dataset.v === '1'; renderSheet(); },
  'block-day': (el) => op('routine.day', { id: +el.dataset.id, weekday: +el.dataset.day, on: el.dataset.on === '1' }),
  'block-color': (el) => setBlock(+el.dataset.id, 'color', el.dataset.c || null),
  'block-delete': (el) => { const b = findBlock(+el.dataset.id); closeSheet(); op('routine.delete', { id: +el.dataset.id, all: UI.routineAll && !!b && blockDays(b).length > 1 }); },

  'habit-toggle': (el) => op('habit.toggle', { id: +el.dataset.id, day: el.dataset.day }),
  'habit-open': (el) => habitSheet(+el.dataset.id),
  'habit-new': () => newHabitSheet(),
  'habit-field': (el) => habitField(el, el.dataset.v),
  'habit-create': async () => {
    const d = HABIT_DRAFT;
    if (!d.name.trim()) { toast('A habit needs a name', true); return; }
    if (await op('habit.add', { name: d.name.trim(), cadence: d.cadence, target: d.cadence === 'weekly' ? d.target : 1, color: d.color })) closeSheet();
  },
  'habit-archive': (el) => { op('habit.archive', { id: +el.dataset.id, archived: el.dataset.v === '1' }); closeSheet(); },
  'habit-delete': (el) => { closeSheet(); op('habit.delete', { id: +el.dataset.id }); },
  'toggle-archived': () => { UI.showArchived = !UI.showArchived; render(); },
  'goal-open': (el) => goalSheet(+el.dataset.id),
  'goal-new': () => goalSheet(null),
  'goal-save': async (el) => {
    const d = GOAL_DRAFT;
    if (!d.title.trim()) { toast('A goal needs a title', true); return; }
    const args = { ...d, deadline: d.deadline || null };
    const r = el.dataset.id ? await op('goal.update', { id: +el.dataset.id, ...args }) : await op('goal.add', args);
    if (r) closeSheet();
  },
  'goal-delete': (el) => { closeSheet(); op('goal.delete', { id: +el.dataset.id }); },

  'proj-filter': (el) => { UI.projFilter = el.dataset.v; render(); },
  'toggle-done-projects': () => { UI.showDoneProjects = true; render(); },
  'project-open': (el) => projectSheet(+el.dataset.id),
  'project-new': () => newProjectSheet(),
  'project-create': async () => {
    const name = $('[data-k="np-name"]').value.trim();
    if (!name) return;
    const r = await op('project.add', { name, status: 'active' });
    if (r) { closeSheet(); setTimeout(() => projectSheet(r.result), 300); }
  },
  'project-status': (el) => op('project.set', { id: +el.dataset.id, field: 'status', value: el.dataset.v }),
  'project-mode': (el) => op('project.set', { id: +el.dataset.id, field: 'from_tasks', value: el.dataset.v === '1' }),
  'project-color': (el) => op('project.set', { id: +el.dataset.id, field: 'color', value: el.dataset.v }),
  'project-delete': (el) => { closeSheet(); op('project.delete', { id: +el.dataset.id }); },

  'note-open': (el) => { const id = +el.dataset.id; if (SHEET) closeSheet(); noteSheet(id); },
  'note-new': async () => { const r = await op('note.add', { body: '' }); if (r) { await load(); noteSheet(r.result, true); setTimeout(() => $('[data-k="n-body"]')?.focus(), 250); } },
  'note-mode': (el) => { flushPending(); SHEET.setMode(el.dataset.v); renderSheet(); if (el.dataset.v === 'edit') setTimeout(() => $('[data-k="n-body"]')?.focus(), 50); },
  'note-pin': (el) => op('note.pin', { id: +el.dataset.id, pinned: el.dataset.v === '1' }),
  'note-delete': (el) => { const id = +el.dataset.id; const s = SHEET; if (s) s.onClose = null; closeSheet(); op('note.delete', { id }); },

  'zone-remove': (el) => { const z = S.zones.filter((_, i) => i !== +el.dataset.i); op('zones.set', { zones: z }); },
  'zone-add': () => {
    const label = $('[data-k="z-label"]').value.trim(), tz = $('[data-k="z-tz"]').value.trim();
    if (!label || !tz) return;
    op('zones.set', { zones: [...S.zones, { label, tz }] });
  },

  'ai-send': () => {
    const el = $('[data-k="ai-input"]');
    const text = el.value.trim();
    if (!text || (AI && AI.busy)) return;
    el.value = '';
    op('ai.send', { text });
  },
  'ai-stop': () => op('ai.stop'),
  'ai-retry': () => op('ai.retry'),
  'ai-new': () => op('ai.new'),
  'ai-decide': (el) => op('ai.decide', { item: +el.dataset.item, idx: el.dataset.idx === undefined ? null : +el.dataset.idx, apply: el.dataset.apply === '1' }),

  theme: (el) => { store.set('cc.theme', el.dataset.v); applyTheme(); render(); },
  unpair: () => { store.del('cc.token'); TOKEN = ''; showPairing(); },
  'change-pc': () => { flushPending(); if (window.CCApp) CCApp.changePc(); },
};

function habitField(el, value) {
  const id = el.dataset.id, f = el.dataset.f;
  if (id === 'new') { HABIT_DRAFT[f] = f === 'target' ? Math.max(1, Math.min(7, +value || 1)) : value; renderSheet(); return; }
  const h = findHabit(+id);
  const next = { name: h.name, cadence: h.cadence, target: h.target, color: h.color, [f]: value };
  if (f === 'target') next.target = Math.max(1, Math.min(7, +value || 1));
  if (next.cadence === 'daily') next.target = 1;
  else if (f === 'cadence') next.target = Math.max(h.target, 3);
  const send = () => { if (next.name.trim()) op('habit.update', { id: h.id, ...next }); };
  if (f === 'name') debounce(`habit-${id}`, send); else send();
}

// Typing (saved after a short pause, like the PC).
const INPUTS = {
  'task-hint': (el) => {
    const k = el.dataset.k, text = el.value;
    debounce(`hint-${k}`, async () => {
      const r = text.trim() ? await api('/api/op', { op: 'task.hint', text }).catch(() => null) : null;
      const h = $(`[data-hint="${k}"]`); if (h) h.textContent = r && r.ok ? r.result : '';
    }, 200);
  },
  'qa-hint': (el) => INPUTS['task-hint'](el),
  'task-set': (el) => { const id = +el.dataset.id, field = el.dataset.field, value = el.value; if (field === 'title' && !value.trim()) return; debounce(`task-${id}-${field}`, () => op('task.set', { id, field, value })); },
  'event-set': (el) => {
    const id = +el.dataset.id, f = el.dataset.f, value = el.value;
    if (f === 'title' && !value.trim()) return;
    debounce(`event-${id}-${f}`, () => { const e = findEvent(id); if (e) { e.input = eventInputWith(e, f, value); op('event.update', { id, ...e.input }); } });
  },
  'block-set': (el) => { const id = +el.dataset.id, f = el.dataset.f, value = el.value; if (f === 'title' && !value.trim()) return; debounce(`block-${id}-${f}`, () => setBlock(id, f, value)); },
  draft: (el) => { SHEET.draft[el.dataset.f] = el.value; },
  'habit-field': (el) => habitField(el, el.value),
  'goal-draft': (el) => { GOAL_DRAFT[el.dataset.f] = el.value; },
  'project-set': (el) => { const id = +el.dataset.id, field = el.dataset.f, value = el.value; if (field === 'name' && !value.trim()) return; debounce(`proj-${id}-${field}`, () => op('project.set', { id, field, value })); },
  'note-body': (el) => { const id = +el.dataset.id, body = el.value; debounce(`note-${id}`, () => op('note.body', { id, body }), 600); },
  'notes-q': (el) => { UI.notesQuery = el.value; render(); },
};

// Pickers, selects, checkboxes (saved right away).
const CHANGES = {
  'task-set': (el) => {
    const id = +el.dataset.id, field = el.dataset.field;
    let value = el.value;
    if (field === 'project') value = value ? +value : null;
    if (field === 'steps') value = +value || 1;
    if (field === 'day' && !value) return;
    op('task.set', { id, field, value: value === '' ? null : value });
  },
  'event-set': (el) => { const id = +el.dataset.id, e = findEvent(id); if (!e) return; if (el.dataset.f === 'date' && !el.value) return; e.input = eventInputWith(e, el.dataset.f, el.value); op('event.update', { id, ...e.input }); },
  'event-allday': (el) => {
    const e = findEvent(+el.dataset.id); if (!e) return;
    const i = { ...e.input };
    if (el.checked) { i.start = null; i.end = null; } else { i.start = '09:00'; i.end = '10:00'; i.end_date = null; }
    op('event.update', { id: e.id, ...i });
  },
  'block-set': async (el) => { if (!el.value) return; const r = await setBlock(+el.dataset.id, el.dataset.f, el.value); if (!r && SHEET) { el.blur(); renderSheet(); } },
  'draft-allday': (el) => { SHEET.draft.all_day = el.checked; renderSheet(); },
  'habit-field': (el) => habitField(el, el.value),
  'goal-draft-project': (el) => { GOAL_DRAFT.project_id = el.value ? +el.value : null; },
  'project-progress': (el) => op('project.set', { id: +el.dataset.id, field: 'progress', value: +el.value }),
  'note-project': (el) => op('note.project', { id: +el.dataset.id, project_id: el.value ? +el.value : null }),
};

// Enter in single-line fields.
const ENTERS = {
  'task-add': async (el) => {
    const text = el.value.trim();
    if (!text) return;
    const project = el.dataset.project ? +el.dataset.project : null;
    el.value = '';
    const h = $(`[data-hint="${el.dataset.k}"]`); if (h) h.textContent = '';
    const r = await op('task.add', { text, project_id: project });
    if (r && r.result.added_to) toast(`Added to ${r.result.added_to}`);
    if (project) refreshProjectTasks(project);
  },
  'qa-add': async (el) => {
    const text = el.value.trim();
    if (!text) return;
    const r = await op('quick.add', { text });
    if (r) { el.value = ''; const h = $('[data-hint="qa"]'); if (h) h.textContent = ''; toast(`Added ${r.result}`); }
  },
  'goal-current': (el) => { const v = el.value.trim(); if (!v) return; el.value = ''; el.blur(); op('goal.current', { id: +el.dataset.id, value: v }); },
  'project-create': () => ACTIONS['project-create'](),
  'ai-send': () => ACTIONS['ai-send'](),
};

document.addEventListener('click', (ev) => {
  // Checkboxes inside a rendered note.
  const box = ev.target.closest('.md input[type="checkbox"][data-task]');
  if (box) {
    ev.preventDefault();
    const id = +box.closest('[data-note]').dataset.note;
    op('note.check', { id, index: +box.dataset.task });
    return;
  }
  const el = ev.target.closest('[data-a]');
  if (el && ACTIONS[el.dataset.a]) { ev.preventDefault(); ACTIONS[el.dataset.a](el, ev); }
});
document.addEventListener('input', (ev) => { const el = ev.target.closest('[data-in]'); if (el && INPUTS[el.dataset.in]) INPUTS[el.dataset.in](el, ev); });
document.addEventListener('change', (ev) => { const el = ev.target.closest('[data-ch]'); if (el && CHANGES[el.dataset.ch]) CHANGES[el.dataset.ch](el, ev); });
document.addEventListener('keydown', (ev) => {
  if (ev.key !== 'Enter' || ev.isComposing) return;
  const el = ev.target.closest('[data-enter]');
  if (!el) return;
  if (el.tagName === 'TEXTAREA' && ev.shiftKey) return;
  ev.preventDefault();
  ENTERS[el.dataset.enter]?.(el);
});
// Save anything typed before the phone puts the page away.
document.addEventListener('visibilitychange', () => { if (document.hidden) flushPending(); else if (TOKEN) load().catch(() => {}); });

// Keep relative things (now-line dimming, zone clocks) current.
setInterval(() => { if (S && !document.hidden && !document.activeElement?.dataset?.k) render(); }, 60000);

// ---------------------------------------------------------------------------------------
// Pairing

function showPairing(message) {
  S = null;
  $('#tabs').innerHTML = '';
  $('#sheet-root').innerHTML = ''; SHEET = null;
  setOnline(true);
  $('#main').innerHTML = `<div class="pair"><img class="logo" src="/icon-192.png" alt=""><h1 style="margin:0;font-size:22px">Command Center</h1><p class="muted" style="margin:0">${esc(message || 'Enter the code shown in Settings → Phone on your PC, or scan its QR code with your camera.')}</p><input id="pair-code" placeholder="ABCD-EFGH-JKMN" autocomplete="off" autocapitalize="characters" spellcheck="false" enterkeyhint="go"><button class="btn primary" id="pair-go" style="width:100%">Connect</button><p id="pair-err" class="small" style="color:var(--bad);margin:0"></p>${window.CCApp ? '<button class="btn" data-a="change-pc">Change PC</button>' : `<a class="btn" href="${APK_URL}">Get the Android app</a>`}</div>`;
  const tryIt = async () => {
    const code = $('#pair-code').value.replace(/[^A-Za-z0-9]/g, '').toUpperCase();
    if (!code) return;
    TOKEN = code;
    try {
      await api('/api/wait?rev=-1&ai=-1');
      store.set('cc.token', TOKEN);
      start();
    } catch (e) {
      $('#pair-err').textContent = e instanceof Unpaired ? "That code doesn't match. Check Settings → Phone on your PC." : e.message || "Can't reach your PC.";
    }
  };
  $('#pair-go').onclick = tryIt;
  $('#pair-code').onkeydown = (e) => { if (e.key === 'Enter') tryIt(); };
}

let started = false;
async function start() {
  if (!TOKEN) return showPairing();
  try { await load(); } catch { /* the banner says so; poll keeps trying */ }
  if (!S && !TOKEN) return;
  if (!started) { started = true; poll(); }
}

if ('serviceWorker' in navigator && window.isSecureContext) navigator.serviceWorker.register('/sw.js').catch(() => {});
applyTheme();
start();
