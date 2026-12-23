# Command Center

A local-first personal dashboard for Windows. Plan your week, track tasks, habits, goals and projects, and keep notes and a calendar in panels you arrange into workspaces, with a small pop-out window for while you work. Written in Rust with [Dioxus](https://dioxuslabs.com) (desktop) and SQLite. Your data never leaves your machine.

---

## Contents

- [Setup](#setup)
- [First run](#first-run)
- [Workspaces and panels](#workspaces-and-panels)
- [Pop-out window](#pop-out-window)
- [Themes](#themes)
- [Modules](#modules): [Planner](#planner) · [Tasks](#tasks) · [Progress](#progress) · [Calendar](#calendar) · [Habits & goals](#habits--goals) · [Projects](#projects) · [Quick notes](#quick-notes)
- [Phone](#phone)
- [Command palette and quick add](#command-palette-and-quick-add)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Data, backups and sample data](#data-backups-and-sample-data)
- [Troubleshooting](#troubleshooting)
- [Architecture](#architecture)
- [Adding a widget](#adding-a-widget)
- [Roadmap and known limitations](#roadmap-and-known-limitations)

---

## Setup

### Download

Grab `command-center.exe` from the [latest release](https://github.com/Contraption8or/command-center/releases/latest) and run it; there's no installer.

- **Windows SmartScreen** may warn about an unrecognised app the first time, because the exe isn't code-signed. Click *More info → Run anyway*.
- **Updates:** the app checks this repository's releases when it starts. When a newer version exists, a banner offers **What's new** and **Download**; replace the old exe with the new one. Turn the check off, or run it by hand, in **Settings → Data → Updates**.
- **What the check sends:** one anonymous request to the GitHub API. Nothing about you or your data is sent.

### Build from source

Requirements:

- Windows 10/11 with the **WebView2 runtime**, which ships with Windows 11 and current Windows 10 builds.
- **Rust** stable (1.83 or newer), MSVC toolchain: <https://rustup.rs>.

Build and run:

```bash
cargo run --release -p command-center
```

- **Build time:** the first build takes a few minutes; later builds are incremental.
- **The program:** `target\release\command-center.exe` is a single self-contained file (about 7 MB) that you can copy anywhere.
- **Pin it:** right-click the running app's taskbar icon → *Pin to taskbar*.
- **Start with Windows:** press `Win+R`, type `shell:startup`, and put a shortcut to the exe in that folder. This also keeps the global quick-add hotkey available all day.

For development:

```bash
cargo run -p command-center        # debug build, keeps a console window for logs
cargo test --workspace             # unit tests (all core logic is tested without a UI)
```

## First run

- **Sample data:** the app starts with realistic sample data (Minecraft-channel projects, tasks, events, habits and so on), dated around today. When you're ready, go to **Settings → Data → Sample data → Clear**. Only sample rows are removed; anything you've added stays.
- **Global hotkey:** the default is `Ctrl+Alt+Space`. If another program already uses it, Settings → Shortcuts shows a warning; type another combination there and press **Apply**. See [Changing the global hotkey](#changing-the-global-hotkey).
- **Dates and times** are picked with the app's own popups (in your theme): a month calendar with **Today**, and hour / minute / AM-PM columns that follow your 12- or 24-hour clock setting, each with **Clear** where the value is optional.
- **Theme and clock:** a dark theme and a 12-hour clock are the defaults. Change either in **Settings → Appearance** (see [Themes](#themes)).

## Workspaces and panels

Everything lives in panels docked in a **workspace**, much like Premiere Pro. The app starts with five: **Plan**, **Overview**, **Projects**, **Calendar** and **Focus**.

- **Move a panel** by dragging its tab. A highlight shows where it will land:
  - the middle or tab strip of another panel stacks it there as a tab
  - an edge of another panel splits that panel
  - the left, right or bottom edge of the window runs it along that whole side
- **Add a panel** with **+** beside the tabs, or by dragging its icon in from the side rail. Close one with the × on its tab.
- **Resize** by dragging the gap between panels.
- **Fill the window** with one panel: click its rail icon or double-click its tab. `Esc` goes back to the workspace.
- **Jump to a panel** with `Ctrl+1…9`: it comes forward if the workspace has it, and opens on its own otherwise.
- **Two side by side, fast:** drop one rail icon on another to get a workspace with just those two.
- **Workspaces button** (top left): switch, create (from what's on screen), rename, reorder, duplicate and delete workspaces. **Save layout** makes the current arrangement the one that **Reset layout** returns to. `Alt+1…9` switches too.

Changes to a layout are kept as you make them, and each workspace remembers its own.

- **Fits any size:** panels scroll inside, and rearrange themselves when they're narrow. To make everything bigger or smaller, set **Settings → Appearance → Interface size** (90–150%, default 100%).
- **The window remembers** its size, position and maximized state between sessions. If it was last on a monitor that's no longer connected, it reopens centered on your main screen.
- **Motion** is kept to brief fades. With Windows' *Animation effects* turned off, they're off too.
- **One copy at a time:** opening Command Center while it's already running brings the open window to the front instead of starting a second copy.
- **Saving:** every change is written to disk the moment you make it, and closing the app folds everything into the main database file. If a save ever fails, an error toast says so.
- **No Windows title bar** (like Discord): the app draws its own minimize, maximize and close buttons at the right of the top bar, so it fills the screen edge to edge when snapped or maximized. Drag the top bar (or empty space in the side rail) to move the window; Windows snapping still works. Double-click there to maximize or restore. Resize from any edge as usual.
- **No loading screens:** everything is read from the local database instantly.

## Pop-out window

Click the small-window button in the top bar, or press `Ctrl+M`, for a little window with four tabs:

- **To-do:** today's progress and list. Add, check off, rename (click the text) and delete tasks.
- **Habits:** this week's grid.
- **Projects:** progress and next steps. Click one to open it in the main window.
- **Schedule:** what's left of today's routine.

It stays on top of other apps (📌 turns that off), remembers where you left it, and updates together with the main window. It closes when the main window does.

## Themes

**Settings → Appearance** has five solid themes and six gradient ones. To make your own, pick the closest one and click **Customize**:

- Every color has a picker and a text box for its hex value.
- **Gradient:** 1–5 colors, with sliders for strength and angle. Remove them all for a solid theme.
- Edits apply as you make them and save by themselves. The built-in themes are never changed; you always edit a copy.

`Ctrl+K` → *Theme: …* switches between the built-in themes, and `Ctrl+Shift+L` toggles light and dark. A phone set to *Same as PC* uses the same theme.

## Modules

### Planner

The week as columns, Monday to Sunday, plus **Later** for things without a day yet. Each column shows that day's events, its tasks and how many are done; the bar at the top is the whole week.

- **Add:** type in the box at the bottom of a day and press `Enter`, or use the form at the top to choose the day and project.
- **Move:** drag a task to another day, to Later, or up and down within a day.
- **Edit:** click a task. Everything about it opens underneath.

### Tasks

- **Today panel:** today's progress and list, with a box to add to it.
- **Tasks panel:** every open task, grouped by day or by project, with a filter.
- **Add a task** by typing it and pressing `Enter`. Choose a day and project beside it, or type the [quick-add tokens](#quick-add-syntax) `!fri`, `@tomorrow` and `#project`; a hint shows how they were read.
- **Later:** the date picker's **Later** plans a task for no particular day. It waits at the end of the list and never counts as late.
- **Detail editor:** click a task to edit its title, notes, due date, which day's list it's on, and its project, or to delete it. Changes save as you type.
- **Step tasks:** add `x3` (2–99) to a task, e.g. `Edit ep 8 x3`, to split it into 3 steps. The check box becomes a progress ring: each click checks off one step (`1/3 · 33%`), right-click (or `Shift+Space`) undoes one, and the last step completes the task. Change the number of steps in the detail editor. Projects that track progress from tasks count partial steps.
- **Deadlines and reminders:** in a task's editor, set a **due time** next to the due date (or type `!fri 5pm` / `!5pm` when adding it), **Remind daily at** a time, and a **Reward for finishing**. You get a desktop reminder an hour and 5 minutes before a deadline, and every day at the daily time until it's done. The reward is worked into the reminder as a proper sentence ("Finish it in the next hour and you can play Minecraft.", "…and you've earned pizza.", "…and you can spend some time gaming."), and the editor previews exactly what it will say. Rows show the due time and a bell for daily reminders.
- **Move tasks between days:** drag a task onto another day's list, such as from Tomorrow into **Today**; it lands where you drop it. Upcoming rows also have a ← **Move to today** button, and the editor has **Today** for future tasks (and **Tomorrow** for today's).
- **Reorder:** drag a task by its handle, or select a row and press `Ctrl+↑` / `Ctrl+↓`.
- **Carry-over:** at startup and whenever the date changes, unfinished tasks from earlier days move to the top of today's list. The app checks the date every 30 seconds and when the window gets focus.
  - A ↻ chip shows how many days a task has slipped, and turns amber at 3 or more.
  - Moving a task to another day yourself resets that count.
- **Chips:** due dates show red when overdue and amber when due today.
- **Done tasks** sink to the bottom. They're hidden behind **Show done**.
- **Delete:** a toast offers **Undo** (or `Ctrl+Z`) for about 7 seconds.

### Progress

- **Today, this week and habits** at a glance; the week is compared with the same days last week.
- **Tasks done per day** for the last 14 days. Hover a bar for its date.
- **Projects, habits and goals**, each with its progress bar and what you did this week. Click a project to open it.

### Calendar

**Reminders:** a desktop notification 5 minutes before a timed event starts (not for all-day or checked-off events). Every reminder also appears inside the app and flashes the taskbar button, so it isn't missed. Turn them off, or send a test, in **Settings → Reminders**; if Windows notifications are switched off for the PC, that section says so and opens the right Windows settings page.
**Task deadlines on the calendar:** open tasks with a due date appear in the agenda, week and month views, marked with a flag in amber. In the week view a deadline with a time is a labelled line at that time, and one without a time sits in the all-day row. Click one to open the task. Checking the task off removes it from the calendar.

- **Upcoming panel:** the next 7 days, skipping empty ones, with a form to add an event.
- **Calendar panel** has three views (your choice is remembered). Use ‹ **Today** › to move between weeks or months.
  - **Agenda:** the next **7 or 14 days**, listing every day so you can see the gaps. Hover a day and press **+** to add an event on it. An event happening now has a green bar; finished ones are dimmed.
  - **Week:** a Monday–Sunday time grid with an all-day row and a red line at the current time. It opens scrolled to the morning, or to just before now.
    - **Drag on empty space** to create an event over that time range, in 15-minute steps. A single click makes a one-hour event. The new event opens in the editor with its title selected.
    - **Drag an event** to move it, including to another day. **Drag its bottom edge** to change the end time. Click it to open it.
    - Overlapping events sit side by side.
    - Your weekly routine is drawn faintly behind the events. The **Routine** button hides or shows it.
  - **Month:** six weeks with up to three events per day plus "+N more".
    - **Double-click** a day to add an event at 9:00.
    - Click a day number or "+N more" to open that week.
- **Editor:** title, date, all-day (with an optional "until" date for multi-day events), start/end time, location and notes. Everything saves as you change it.
- **Times:**
  - Moving the start keeps the duration.
  - An end time before the start runs past midnight, so a 10 PM–1 AM stream works.
- **Color:** pick one of eight colors (or Default, the theme accent) in the editor or from the right-click menu. Week blocks, month entries and the agenda dot all use it.
- **Delete:** in the editor or from the right-click menu, with Undo.
- **Check off an event:** right-click it (in the Upcoming panel, the agenda, week or month) → **Mark as done**. It's added to today's completed tasks and shows struck through with a check. **Mark as not done** removes that task again; deleting the task, or un-checking it in Tasks, also un-checks the event.
- **Quick add:** use the `e` prefix, for example `e Dentist @fri 9:15-10`. See [Quick-add syntax](#quick-add-syntax).

#### Timezones

The panel to the right of the calendar converts times for the people you work with.

- **What it shows:** with an event selected, each zone shows that event's time, the date, and a "+1 day" / "-1 day" tag when the date differs from yours. With nothing selected, it shows the current time in each zone.
- **Each zone's label** shows its abbreviation and its offset from you, e.g. `GMT · +6h`. Both follow daylight saving automatically.
- **Plan in someone else's time:** with a manual event selected, edit the time in any zone's row. Setting London to 8:00 PM moves the event to 8 PM London time, converted to your time, and keeps its length.
- **Zones:** the defaults are Los Angeles, New York, London, Berlin and Sydney. Click ⚙ to remove zones or add your own, with a name ("Alex") and an IANA zone ("Europe/London"); the zone field suggests names as you type.

#### Copy a time for Discord

**Right-click any time** to copy it for Discord. This works on events in the week and month grids, agenda rows, the editor's date line, and any row in the timezone panel. Right-clicking an event also offers **Mark as done**, its **colors** and **Delete event** (manual events only) above the copy options.

| Option | Copies | Discord shows (in each reader's own time zone) |
|---|---|---|
| Weekday, date and time | `<t:…:F>` | Thursday, November 12, 2026 12:45 PM |
| Date and time | `<t:…:f>` | November 12, 2026 12:45 PM |
| Time | `<t:…:t>` | 12:45 PM |
| Date | `<t:…:D>` | November 12, 2026 |
| Relative | `<t:…:R>` | in 2 days |

Paste the tag into a Discord message: everyone who reads it sees the time converted to their own time zone. **Copy as text for every zone** instead copies one plain line per zone (yours plus every saved zone), for places that don't understand Discord tags.

**Google Calendar (prepared, not connected yet).** The groundwork is in place:

- The `events` table already stores `source`, `external_id` and `calendar_id`.
- `crates/core/src/calendar.rs` defines an `EventSource` trait plus a tested `sync()`. Within the synced date range it adds new events, updates changed ones in place, and removes events deleted at the source.
- Synced events show a source chip and open read-only.

Connecting Google means implementing `EventSource` for the Calendar API (OAuth sign-in, token stored locally) and adding a "Sync now" button and a timer.

### Habits & goals

- **Habit tracker panel:** this week, Monday to Sunday, one row per habit. Click a day to check it. Each row shows the count so far and the streak (`9d` = days, `3w` = weeks).
- **Habits & goals panel:** the same grid with each habit's history, and goals beside it. Both have a form to add more.

**Habits** are **daily** or **N times a week** (1–7). Weeks start on Monday.

- **Check in:** click the round button. A weekly habit's button shows this week's count (`1/3`) and turns your color once the target is met.
- **Heatmap:** the last 26 weeks, one column per week, Monday at the top. Click any past day to add or remove a check-in, which is handy for catching up.
- **Stats:** current streak, best streak, and completion rate. The rate covers the last 30 days for daily habits and the last 4 full weeks for weekly ones.
- **Streak rules:** a streak isn't broken until its period is over.
  - A daily streak stays alive until midnight even if you haven't checked in yet today.
  - The current week only counts toward a weekly streak once its target is met.
- **Edit (⚙):** name, daily or weekly, times per week, and color.
  - **Archive** hides the habit but keeps its history.
  - **Delete** removes it (with Undo).

**Goals** move a number from a start value to a target, optionally by a deadline.

- **Progress** is measured from start to target, so goals that go down (debt, weight) work too.
- **Pace** compares your progress with a straight line from the day you created the goal to its deadline:
  - **Ahead**, **On track** (within ±10 percentage points) or **Behind**
  - **Done** once you reach the target, **Overdue** after the deadline
- **Footer:** deadline, days left, and how much you need **per week** to finish on time.
- **Update:** type a new value in the box and press Enter.
- **Edit (⚙):** title, start, current, target, unit, deadline and linked project. Delete has Undo.

### Projects

- **Project status panel:** active, planned and paused projects with progress, tasks done and next step.
- **Projects panel:** a table with status, progress, tasks done, what got done this week and the next step. Change the status or next step right in the row, and filter by status at the top. The box above adds a project, whose progress starts out counting its tasks.
- **Detail panel:** click a project to edit its name, status, next action, description and color. Everything saves as you type.
- **Progress** is set per project:
  - **Manual:** drag the bar to set it, in steps of 5%. Marking a manual project **Done** fills it to 100%.
  - **From tasks:** done ÷ total of the linked tasks, updated live as you tick tasks off anywhere.
- **Linked tasks** are listed in the panel.
  - A task added there is linked automatically; so is any task added with `#project` in quick add or a task field.
  - Check them off or edit them in place. They can't be dragged here, because manual order belongs to each day's list.
- **Linked notes** are listed with how long ago each was edited. Click one to open it in Notes; **+** creates a new note linked to the project.
- **Delete** keeps the project's tasks and notes, just unlinked. **Undo** restores the project and re-links them.

### Quick notes

- **Notes panel:** a searchable list next to an editor with **Write / Split / Preview** modes (your choice is remembered).
- **Markdown:** headings, bold/italic, lists, `- [ ]` checklists, tables, code, quotes and links.
  - Click a checkbox in the preview to tick it; the source text updates to match.
  - Links open in your default browser. Only `http`, `https` and `mailto` links are followed.
  - Raw HTML in a note is shown as text and never run.
- **Pin** keeps a note at the top. The **project** dropdown links the note to a project, and it then appears in that project's panel.
- **New note:** `Ctrl+N` from anywhere, the **+** button, or quick add with `n …`. A new note left empty is discarded when you switch away.
- **Title:** a note's title is its first line, with Markdown symbols stripped.
- **Search:** `Ctrl+F` in the notes view searches note text and project names.
- **Delete:** with Undo.

### Weekly routine

Time blocks that repeat every week (`Ctrl+8`). It starts with a base week: two three-hour work blocks each weekday, with weekends free.

- **Schedule panel:** what's on now and what's left today.
- **Routine panel:** a Monday–Sunday grid. **Drag on empty space** to add a block, **drag a block** to move it, and **drag its bottom edge** to change its end.
- **Editor:** name, times, what it's for on that day, which days it repeats on, and a color. For a block on several days, **Change it on** picks whether edits, drags and Delete apply to all of them or just that day. What it's for is always per day.
- Changing a block on just one day makes it separate from the others. Dropping a block on another day moves only that one.
- **Reset** goes back to the base week. Moves, deletes and resets can be undone.
- On your phone, today's blocks are on the Today screen, and the whole week can be edited under **More → Routine**.

### Claude assistant

Chat with Claude about your plans (`Ctrl+7`, the ✦ icon in the rail, or `Ctrl+K` → *Ask Claude*). It can see your tasks, events, projects, habits, goals and note titles. **It never changes anything itself:** it proposes changes, and you apply them.

**Setup**

1. Create an API key at console.anthropic.com. API usage is billed by Anthropic to that account, separately from any Claude subscription.
2. Paste the key into the assistant view, or into **Settings → Claude assistant**. It's stored in **Windows Credential Manager** under "CommandCenter", never in the database or backups. If no key is stored, the `ANTHROPIC_API_KEY` environment variable is used.
3. Optional: choose the model in Settings. **Claude Opus 5.5** is the default; **Claude Sonnet 5.5** costs half as much. A new model applies to new chats.

**Using it**

- Ask anything ("plan my day", "what's slipping?", "fit editing time around my deadlines"), or tap a starter.
- Replies stream in as Markdown.
- When Claude suggests changes, they appear as a card. Each line reads plainly (e.g. *Task "Grade ep 9": move to Thu Nov 12*) with Claude's reason underneath. Click **Apply** or **Skip** on each line, or **Apply all** / **Skip all**.
- Applied changes take effect immediately everywhere in the app, and Claude is told what you applied and skipped in your next message.
- Claude can propose these changes:
  - **Tasks:** add (with due date, project and steps), move, rename, re-date, complete, delete
  - **Events:** add, move, delete
  - **Projects:** change status or next action
  - **Notes:** add
  - It can also read a note's full text when it needs to.
- **Stop** cancels a reply in progress. **Retry** resends after an error. **New chat** starts fresh.
- The header shows tokens used this chat and an estimated cost at list prices.
- Chats are not saved: closing the app or starting a new chat clears them.

**What gets sent, and the cost**

- **What's sent:** each message includes a compact text snapshot of your data: today's and upcoming tasks, the next 3 weeks of events, open projects, habits, goals and the 25 most recent note titles. Note bodies are sent only when Claude reads one.
- **Size:** the snapshot is roughly 1,000 tokens with the sample data. It's re-sent only when your data has changed since the last message.
- **Caching:** requests use prompt caching, so the earlier conversation is billed at a tenth of the input price on later turns.
- **Typical cost:** a typical planning exchange on Opus 5.5 costs a few cents.
- **Settings:** Claude Opus 5.5 at effort `medium`, streaming, with Anthropic's server-side refusal fallback on.

**Errors:** a rejected key, an empty balance, rate limits and overload each show a plain message in the chat. Temporary failures are retried automatically (twice) before you see them.

## Phone

Command Center can serve a phone-sized version of itself to your phone. It works on the same data as the PC, so anything you add or change on either one shows up on the other within a second. Use it in the **Android app** (full-screen, its own icon) or in the phone's browser.

**Turn it on:** **Settings → Phone → Phone access → On**.
- **Firewall prompt:** the first time, Windows asks whether Command Center may use the network. Allow it on **private networks**. If you click Cancel, the phone can't connect; to fix that later, allow `command-center.exe` in *Windows Security → Firewall & network protection → Allow an app through firewall*.

**Android app** (recommended):
1. On the phone, download `command-center.apk` from the [latest release](https://github.com/Contraption8or/command-center/releases/latest). It's also linked from the browser version's **Settings**.
2. Open it and allow your browser to *install unknown apps* when Android asks. Play Protect may warn that it doesn't recognise the app (it isn't from the Play Store): choose *Install anyway*.
3. Open **Command Center**. It looks for your PC on the Wi-Fi and lists it; tap **Connect**, then type the code from Settings → Phone. You can also type an address yourself, such as a Tailscale one.
4. Later versions install over the old one and keep your pairing. **More → Settings → Change PC** picks another address.

**In the browser:** scan the QR code with the phone's camera and open the link. That pairs the phone. You can also open the address shown and type the code instead. **New code** unpairs every phone and app.

**What's on the phone:**
- **Today:** today's tasks, the next 7 days, habits, goals, active projects and recent notes. The **+** button is quick add, with the same syntax as the PC (`e` events, `n` notes, `!fri 5pm`, `@tomorrow`, `#project`, `x3`).
- **Tasks:** today and upcoming. Check off tasks or steps, use ← to move a task to today, and tap a task to edit everything the PC editor has: due date and time, list day, project, steps, daily reminder, reward (with the reminder preview), notes, order and delete.
- **Calendar:** an agenda (7 or 14 days) and a month view, with task deadlines. Add, edit, recolor, check off or delete events. Each event shows its time in your saved timezones and has the Discord copy buttons.
- **Notes:** search, read (tap a checkbox to tick it), edit in Markdown, pin, link to a project and delete.
- **More:**
  - **Habits & goals:** check-ins, the 26-week heatmap (tap a day to fix it), stats, and adding or editing habits and goals.
  - **Projects:** status, next action, description, color, progress, and the project's tasks and notes.
  - **Assistant:** the same conversation as the PC. It runs on the PC with the PC's key; you approve or skip its suggestions from the phone.
  - **Timezones** and the phone's own **theme** (or *Same as PC*).
- **Delete** shows **Undo** for 7 seconds, as on the PC.

**Away from home (Tailscale):** on your home Wi-Fi the phone connects directly. To use it anywhere, install [Tailscale](https://tailscale.com/download) on the PC and the phone and sign in to the same account on both. Settings → Phone then also shows a *Tailscale* address; pair using that one, and it works at home and away.

**Good to know:**
- **The PC must be on** with Command Center running. When the phone can't reach it, a banner says so, and the phone reconnects by itself.
- **Reminders still go off on the PC.** The phone doesn't show notifications, because browsers only allow them on HTTPS pages.
- **Home network address:** it can change when your router gives the PC a new one. If it does, pair again from Settings, or use Tailscale, whose address doesn't change.
- **Pickers:** the phone uses Android's own date and time pickers, which follow the phone's light or dark mode.
- **Not on the phone:** the week time grid with dragging, editing an event in another zone's time, workspaces, the theme editor, and PC-only settings (data folder, backups, hotkey).
- **Security:** only paired phones can read or change anything. The code is 12 characters, and after 20 wrong tries the PC refuses all phone requests for a few minutes. Traffic on your home network isn't encrypted; over Tailscale it is.

## Command palette and quick add

- **Command palette** (`Ctrl+K`):
  - Fuzzy search over every place and action.
  - **Content search:** matching tasks (title or project), notes (text), projects (name or next action), upcoming events (title or location), and habits and goals (name) are listed under their module. Choosing one opens it.
  - If nothing matches, **Add "…"** sends the text to quick add.
- **Quick add** (`Ctrl+J` in the app, or the global hotkey from any app): one line becomes a task, note or event, with a live preview of how it was read.
- **Global hotkey:** works while Premiere, OBS or a game has focus. It brings the window up with quick add open; `Enter` saves, `Esc` cancels, and the window minimizes again so you land back where you were.

### Quick-add syntax

```text
Color-grade ep 7 !fri #survival     task on today's list, due Friday, linked to "Hardcore Survival S3"
Record door build @tomorrow         task on tomorrow's list
Renew domain !+5                    task due five days from now
Record Debug World !fri 5pm         task due Friday at 5 PM (`!5pm` = today at 5 PM)
Edit ep 8 x3                        task with 3 steps (each check-off = 33%)
n Ideas: world-shrinks challenge    note (also "note …", "n:", "note:")
e Dentist @fri 9:15-10              event Friday 9:15–10:00 (also "event …")
e Thumbnail review 3-4pm            event today 3–4 PM
e Rent due @2026-12-01              all-day event (no time given)
```

| Token | Meaning |
|---|---|
| `!date` | Task due date |
| `@date` | The day a task appears on (default: today), or an event's date |
| `x3` | Split a task into 3 steps (2–99) |
| `#name` | Link a task to a project. Matches the start of the name or any word in it, ignoring case and punctuation (`#ppcurves` → "PP Curves panel") |

- **Dates:** `today`, `tomorrow`/`tmr`, a weekday (`fri`, `friday`; today counts if it matches), `+N` days, or `YYYY-MM-DD`.
- **Event times:** `9:15`, `14:30`, `8pm`, `12:30am`, or ranges like `9-10:30` and `3-4pm`.
- **Left in the title:**
  - A bare number such as the `9` in "ep 9", which is never read as a time.
  - Unrecognised `!words`.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+K` | Command palette (press again to close) |
| `Ctrl+J` | Quick add |
| `Ctrl+Alt+Space` *(default, configurable)* | **Global** quick add, from any app |
| `Ctrl+0` | Back to the workspace |
| `Alt+1` … `Alt+9` | Switch workspace |
| `Ctrl+M` | Pop-out window |
| `Ctrl+1` … `Ctrl+9` | Planner · Tasks · Calendar · Projects · Habits & goals · Progress · Routine · Notes · Claude |
| `Ctrl+N` | New note |
| `Ctrl+F` | Search notes (in the notes view) |
| `Ctrl+,` | Settings |
| `Ctrl+Shift+L` | Toggle light / dark |
| `Ctrl+Z` | Undo the last delete while its toast is showing |
| Right-click a time | Copy it as a Discord timestamp (or as text for every zone) |
| Right-click an event | Mark it done, recolor or delete it, or copy its time |
| `Esc` | Leave a text field → close an overlay → back to the workspace |
| `↑` `↓` `Enter` | Move and run in the palette |

**Task lists** (select a row by clicking its empty space or with `Tab`):

| Key | Action |
|---|---|
| `↑` `↓` | Previous / next task |
| `Space` | Mark done / not done |
| `Shift+Space` | Undo one step (step tasks) |
| `Enter` | Open / close the detail editor |
| `T` | Move to tomorrow |
| `Delete` | Delete (undoable) |
| `Ctrl+↑` `Ctrl+↓` | Move the task up / down |

Only the global hotkey works when Command Center isn't focused, so the other shortcuts never clash with Premiere's `Ctrl+K` (Razor) or any other app.

### Changing the global hotkey

1. Go to **Settings → Shortcuts**.
2. Type a combination such as `Ctrl+Shift+Alt+Q` and press **Apply**. It takes effect immediately.

- **Modifiers:** `Ctrl`, `Alt`, `Shift`, `Super`.
- **Keys:** letters, digits, `F1`–`F24`, `Space`, and so on.
- **Conflicts:** if another program already owns the combination, a warning appears. Choose one Premiere doesn't use, because a global hotkey takes that keystroke away from every other app.

## Data, backups and sample data

Everything lives in one **data folder**, `%APPDATA%\CommandCenter\data` unless you pick another:

| What | Where (inside the data folder) |
|---|---|
| Database | `command-center.db` |
| Automatic and safety backups | `backups\` |
| WebView cache | `webview\` |

- **Pick the folder:** Settings → Data → **Change…**. If the folder is empty, your data is copied there; if it already has Command Center data (say, from another PC on a synced drive), that data is used instead. Either way the old folder is left as it was, and the app restarts on the new one. **Use standard** goes back to `%APPDATA%`. The choice is saved in `%APPDATA%\CommandCenter\data-folder.txt`.
- **Open the folder:** Settings → Data → **Open**.
- **For testing:** the `COMMAND_CENTER_DATA` environment variable overrides the folder for one run.
- **Format:** the database is a normal SQLite file that any SQLite browser can open.
  - Money is stored as integer cents.
  - Dates are `YYYY-MM-DD`.
  - Timestamps are local `YYYY-MM-DDTHH:MM:SS`.

### Backups

- **Automatic:** once a day (at startup or when the date changes) the app writes `backups\auto-YYYY-MM-DD.ccbackup` and keeps the newest **7**. Settings → Data shows the latest one and opens the folder.
- **Export:** `Ctrl+K` → *Export backup…* or Settings → Data writes a complete, consistent snapshot to a `.ccbackup` file you choose. The file is itself a SQLite database.
- **Restore:** *Restore from backup…* replaces all current data.
  - A safety copy of your current data is written to `backups\pre-restore-<timestamp>.ccbackup` first.
  - Backups from older app versions are upgraded automatically.
- **Pruning:** only `auto-` files are ever removed. Manual exports and safety copies are kept.

Automatic backups live next to the database, on the same disk. For protection against a failed drive, export to (or sync the backups folder to) another disk or a cloud folder now and then.

### Sample data

Every sample row is marked `seed = 1`.

- **Clear** deletes only those rows. Tasks and notes you added keep working; if one was linked to a sample project, it's simply unlinked.
- **Reload** clears the sample rows and inserts a fresh set dated around today.
- Once cleared, sample data never comes back unless you press Reload.

## Troubleshooting

- **Global hotkey shows "already used by another app":** another program has registered that combination. Pick a different one in Settings → Shortcuts.
- **The global hotkey does nothing after closing the window:** closing quits the app, which also stops the hotkey. Minimize the window instead, or start the app with Windows (see [Setup](#setup)).
- **A blank or white window on start:** the WebView2 runtime is missing or broken. Install the Evergreen runtime from Microsoft's WebView2 page.
- **"Could not open the database":** the data folder isn't writable, or the file is locked by another copy of the app that's already running. Close the other copy, or check the folder's permissions.
- **"Database schema … is newer than this app":** the database was opened by a newer build. Update the app; it never downgrades data.

## Architecture

```text
command-center/
  Cargo.toml                    workspace
  crates/
    core/                       cc-core: no UI, fully unit-tested
      src/db.rs                 connection, data dir, settings, migrations runner, LIKE escaping
      src/migrations/*.sql      schema, one file per version (never edit a shipped one)
      src/model.rs              quick-add apply, project lookup, overview summary
      src/model/tasks.rs        task lists, carry-over, reorder, search, undo
      src/model/progress.rs     tasks done per day and per project
      src/model/notes.rs        notes, search, checkbox toggling
      src/model/projects.rs     projects, task-based progress, delete/undo with re-linking
      src/model/events.rs       events, day ranges, multi-day and overnight handling
      src/model/habits.rs       habits, check-ins, daily/weekly streaks and rates
      src/model/routine.rs      weekly routine blocks, repeats, the base week
      src/model/goals.rs        goals, percent, pace, needed-per-week
      src/calendar.rs           EventSource trait + sync() for external calendars
      src/tz.rs                 time zone conversion, Discord <t:…> timestamps
      src/update.rs             GitHub Releases lookup and version comparison
      src/ai/mod.rs             assistant: system prompt, tools, data snapshot, applying approved changes
      src/ai/api.rs             Messages API over raw HTTP: request, SSE parsing, errors, retries
      src/markdown.rs           Markdown → safe HTML, titles, snippets
      src/quick_add.rs          quick-add parser (tasks, notes, events, dates, times)
      src/seed.rs               sample data, clear and reload
      src/backup.rs             export, restore, daily automatic backups
    app/                        command-center: the Dioxus desktop app
      assets/style.css          base styles and module views
      assets/dock.css           top bar, rail, docked panels, planner, progress, theme editor, pop-out
      src/main.rs               database bootstrap, window config
      src/window_state.rs       window size/position/maximized persistence, themed title bar, app icon
      src/updates.rs            update check against GitHub Releases, banner
      src/theme.rs              built-in and custom themes → CSS variables
      src/panels.rs             every panel that can be docked
      src/mini.rs               pop-out window
      src/store.rs              Store: DB handle + change signal
      src/state.rs              Ui signals, View, Command, Action, toasts with undo
      src/shell/                rail, top bar, docking (dock.rs, layout.rs), theme editor, palette, quick add, settings, keys, time menu
      assets/calendar.css       week/month grid, timezone panel and time-menu styles
      assets/assistant.css      Claude chat, proposal cards
      src/widgets/              one folder per module + REGISTRY
      src/phone/                phone access: web server, JSON API, bridge to the window (assistant, refresh)
      phone/                    the phone app (index.html, app.js, app.css), embedded in the exe
  android/                      Android app: WebView onto the PC, Wi-Fi discovery (built by .github/workflows/android.yml)
```

**Why there are no loading spinners:** the `Store` reads SQLite synchronously during render. Local queries take microseconds, so there's nothing to wait for. Each read subscribes the component to a revision signal, and each write bumps it, so every view showing data re-renders after a change.

**Phone sync:** the phone server keeps its own SQLite connection to the same file. Its writes tell the window to re-read (a revision bump without writing), and every write on either side wakes the phones' long-poll (`/api/wait`), so both stay current without polling the database.

## Adding a widget

Example: a *Video pipeline* widget (script → record → edit → published).

1. **Schema (if it stores data).** Add `crates/core/src/migrations/002_pipeline.sql`:
   ```sql
   CREATE TABLE pipeline_items (
       id INTEGER PRIMARY KEY, title TEXT NOT NULL,
       stage TEXT NOT NULL DEFAULT 'script', project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL,
       position INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL, seed INTEGER NOT NULL DEFAULT 0
   );
   ```
   Append it to `MIGRATIONS` in `crates/core/src/db.rs`. Existing databases are upgraded on the next launch, and automatic backups mean you can always roll back.
2. **Logic.** Put queries in `crates/core/src/model/pipeline.rs`, declare it in `model.rs`, and add tests.
3. **Sample data (optional).** Insert rows with `seed = 1` in `seed.rs` and add the table to `SEED_TABLES`, children first.
4. **UI.** Create `crates/app/src/widgets/pipeline.rs` (or a `pipeline/` folder for bigger widgets):
   ```rust
   use super::WidgetDef;
   use crate::{icons, state::{Action, Command, View}, store::use_store};
   use dioxus::prelude::*;

   pub static DEF: WidgetDef = WidgetDef {
       id: "pipeline",            // stable forever: used in saved settings and layout
       title: "Pipeline",
       icon: icons::PROJECTS,     // or add a new path in icons.rs
       full, commands,
       search: None,              // or Some(fn(&Db, &str) -> Vec<Hit>) for palette content search
       open_item: None,           // or Some(fn(i64)): select that item before the full view opens
       on_message: None,          // or Some(fn(&Store, Ui, &str)): page messages "pipeline:…"
   };

   fn full() -> Element {
       let store = use_store();
       let n = store.read(|db| db.count("SELECT count(*) FROM pipeline_items WHERE stage != 'published'"));
       rsx! { div { class: "pane", "{n} in progress" } }
   }
   fn commands() -> Vec<Command> {
       vec![Command::new("Go to", icons::PROJECTS, "Pipeline", Action::Open(View::Widget("pipeline")))]
   }
   ```
5. **Register it.** In `crates/app/src/widgets/mod.rs`, add `pub mod pipeline;` and `&pipeline::DEF` to `REGISTRY`.
   - Its position in the list sets its place in the side rail and its `Ctrl+<number>` shortcut.
   - It can be docked in any workspace. To put it in a default one, add it in `shell/layout.rs`. Smaller companion panels go in `panels.rs`.

How widget code runs:

- `full` is a plain function that may use hooks; the shell runs it inside its own keyed component.
- Use `store.read(..)` while rendering and `store.write(..)` in event handlers.
- Shared building blocks: `ProgressBar`, `ago()`, `tasks::{TaskList, AddTask}`, and toasts with undo (`ui.notify_undo`).
- Palette entries can run any function through `Action::Run(fn(&Store, Ui))`.

## Roadmap and known limitations

1. ~~App shell, layout, data layer, palette, quick add, backup, sample data~~
2. ~~Tasks: list, check off, drag to reorder, due dates, carry-over at midnight~~
3. ~~Quick notes: Markdown editor with autosave, pin, link to project~~
4. ~~Projects: cards, status, next action, progress (manual or from tasks)~~
5. ~~Upcoming events: 7–14 day agenda, manual entry, `EventSource` trait for Google Calendar later~~
6. Spending *(not in the app yet)*: manual entry, bank CSV import with column mapping and rules, month comparison, category budgets. *On hold.* The tables (`expenses`, `expense_categories`, `import_profiles`, `category_rules`) and sample data already exist.
7. ~~Habits & goals: daily/weekly habits, streaks, heatmap; goals with target and deadline~~
8. ~~Polish: saved window state, workspaces, themes, pop-out window, daily automatic backups, app icon, README~~

Ideas for later: Google Calendar sync, a system-tray mode (so closing the window keeps the hotkey alive), YouTube channel stats, an upload schedule, and a video pipeline widget.

Known limitations:

- **Explorer icon:** the exe file itself shows the default program icon in Explorer. The window and taskbar use the app's own icon.
- **Not tested by hand during development:**
  - drag-to-reorder and `Ctrl+↑/↓` in task lists
  - the `Ctrl+N` and `Ctrl+F` shortcuts
  - opening a link from a note

  The underlying logic is unit-tested. These paths need a real mouse or keyboard, which the automated checks couldn't simulate.
