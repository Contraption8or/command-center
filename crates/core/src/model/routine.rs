//! Weekly routine: time blocks that repeat every week. The same block on several days shares
//! a group, so one edit can change all of them; `detail` (what it's for) is per day.

use crate::db::Db;
use crate::model::events::time_range;
use anyhow::{bail, Result};
use chrono::{Datelike, NaiveDate, NaiveTime};
use rusqlite::{params, Row};

pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const DAY_MIN: i64 = 1440;
const SEEDED: &str = "routine.seeded";

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub id: i64,
    /// Blocks with the same group are one block repeated on several days.
    pub group: i64,
    /// 0 = Monday … 6 = Sunday.
    pub weekday: i64,
    /// Minutes after midnight; `end` can be 1440 (midnight).
    pub start: i64,
    pub end: i64,
    pub title: String,
    pub detail: String,
    /// Hex colour, `None` = the theme accent.
    pub color: Option<String>,
}

impl Block {
    pub fn time_label(&self, h12: bool) -> String {
        time_range(min_time(self.start), min_time(self.end), h12)
    }
    pub fn is_now(&self, minute: i64) -> bool {
        self.start <= minute && minute < self.end
    }
}

/// Minutes after midnight as a clock time (1440 = midnight).
pub fn min_time(m: i64) -> NaiveTime {
    NaiveTime::from_num_seconds_from_midnight_opt((m.rem_euclid(DAY_MIN) * 60) as u32, 0).unwrap_or_default()
}

/// 0 = Monday … 6 = Sunday.
pub fn weekday(d: NaiveDate) -> i64 {
    d.weekday().num_days_from_monday() as i64
}

const COLS: &str = "id, group_id, weekday, start_min, end_min, title, detail, color";

fn from_row(r: &Row) -> rusqlite::Result<Block> {
    Ok(Block {
        id: r.get(0)?,
        group: r.get(1)?,
        weekday: r.get(2)?,
        start: r.get(3)?,
        end: r.get(4)?,
        title: r.get(5)?,
        detail: r.get(6)?,
        color: r.get(7)?,
    })
}

fn query(db: &Db, tail: &str, arg: i64) -> Vec<Block> {
    let run = || -> rusqlite::Result<Vec<Block>> {
        let mut st = db.conn.prepare(&format!("SELECT {COLS} FROM routine_blocks {tail}"))?;
        let rows = st.query_map([arg], from_row)?.collect();
        rows
    };
    run().unwrap_or_default()
}

/// Every block, Monday first, in time order.
pub fn list(db: &Db) -> Vec<Block> {
    query(db, "WHERE id > ?1 ORDER BY weekday, start_min, end_min, id", 0)
}

pub fn for_day(db: &Db, weekday: i64) -> Vec<Block> {
    query(db, "WHERE weekday = ?1 ORDER BY start_min, end_min, id", weekday)
}

pub fn get(db: &Db, id: i64) -> Option<Block> {
    query(db, "WHERE id = ?1", id).pop()
}

/// The same block on every day it appears (including itself).
fn group(db: &Db, group: i64) -> Vec<Block> {
    query(db, "WHERE group_id = ?1 ORDER BY weekday, start_min, id", group)
}

/// Weekdays the block appears on.
pub fn days(db: &Db, b: &Block) -> Vec<i64> {
    let mut d: Vec<i64> = group(db, b.group).iter().map(|x| x.weekday).collect();
    d.dedup();
    d
}

fn new_group(db: &Db) -> Result<i64> {
    Ok(db.conn.query_row("SELECT COALESCE(MAX(group_id), 0) + 1 FROM routine_blocks", [], |r| r.get(0))?)
}

fn check(weekday: i64, start: i64, end: i64) -> Result<()> {
    if !(0..7).contains(&weekday) {
        bail!("bad weekday {weekday}");
    }
    if start < 0 || end > DAY_MIN || end <= start {
        bail!("The end has to be after the start");
    }
    Ok(())
}

fn put(db: &Db, b: &Block) -> Result<()> {
    db.conn.execute(
        &format!("INSERT OR REPLACE INTO routine_blocks({COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)"),
        params![b.id, b.group, b.weekday, b.start, b.end, b.title, b.detail, b.color],
    )?;
    Ok(())
}

pub fn add(db: &Db, weekday: i64, start: i64, end: i64, title: &str) -> Result<i64> {
    check(weekday, start, end)?;
    if title.trim().is_empty() {
        bail!("The block needs a name");
    }
    let g = new_group(db)?;
    db.conn.execute(
        "INSERT INTO routine_blocks(group_id,weekday,start_min,end_min,title) VALUES (?1,?2,?3,?4,?5)",
        params![g, weekday, start, end, title.trim()],
    )?;
    Ok(db.conn.last_insert_rowid())
}

fn need(db: &Db, id: i64) -> Result<Block> {
    get(db, id).ok_or_else(|| anyhow::anyhow!("That block is gone"))
}

/// Change a block, and with `all` the same block on its other days. Changing just one day of
/// a repeating block makes that day's block its own. Returns the blocks as they were.
fn change(db: &mut Db, id: i64, all: bool, f: impl Fn(&mut Block)) -> Result<Vec<Block>> {
    let b = need(db, id)?;
    let members = group(db, b.group);
    let own_group = if !all && members.len() > 1 { Some(new_group(db)?) } else { None };
    let old: Vec<Block> = members.into_iter().filter(|m| all || m.id == id).collect();
    let mut new = old.clone();
    for m in &mut new {
        f(m);
        check(m.weekday, m.start, m.end)?;
    }
    if new == old {
        return Ok(Vec::new());
    }
    let tx = db.conn.transaction()?;
    for m in &new {
        tx.execute(
            "UPDATE routine_blocks SET group_id=?2, weekday=?3, start_min=?4, end_min=?5, title=?6, color=?7 WHERE id=?1",
            params![m.id, own_group.unwrap_or(m.group), m.weekday, m.start, m.end, m.title, m.color],
        )?;
    }
    tx.commit()?;
    Ok(old)
}

pub fn set_title(db: &mut Db, id: i64, title: &str, all: bool) -> Result<Vec<Block>> {
    if title.trim().is_empty() {
        bail!("The block needs a name");
    }
    change(db, id, all, |b| b.title = title.to_string())
}

pub fn set_color(db: &mut Db, id: i64, color: Option<&str>, all: bool) -> Result<Vec<Block>> {
    change(db, id, all, |b| b.color = color.map(str::to_string))
}

/// What the block is for on its day (always just that day).
pub fn set_detail(db: &Db, id: i64, detail: &str) -> Result<()> {
    db.conn.execute("UPDATE routine_blocks SET detail = ?2 WHERE id = ?1", params![id, detail])?;
    Ok(())
}

/// Move or resize. Dropping a block on another day moves only that one.
pub fn place(db: &mut Db, id: i64, weekday: i64, start: i64, end: i64, all: bool) -> Result<Vec<Block>> {
    let all = all && need(db, id)?.weekday == weekday;
    change(db, id, all, |b| {
        if !all {
            b.weekday = weekday;
        }
        b.start = start;
        b.end = end;
    })
}

/// New start, keeping the length (cut off at midnight).
pub fn set_start(db: &mut Db, id: i64, start: i64, all: bool) -> Result<Vec<Block>> {
    let b = need(db, id)?;
    place(db, id, b.weekday, start, (start + b.end - b.start).min(DAY_MIN), all)
}

/// New end; 0 means midnight at the end of the day.
pub fn set_end(db: &mut Db, id: i64, end: i64, all: bool) -> Result<Vec<Block>> {
    let b = need(db, id)?;
    place(db, id, b.weekday, b.start, if end == 0 { DAY_MIN } else { end }, all)
}

/// Repeat the block on another day, or take it off that day. Returns any removed blocks.
pub fn set_day(db: &mut Db, id: i64, weekday: i64, on: bool) -> Result<Vec<Block>> {
    let b = need(db, id)?;
    check(weekday, b.start, b.end)?;
    let there: Vec<Block> = group(db, b.group).into_iter().filter(|m| m.weekday == weekday).collect();
    if on {
        if there.is_empty() {
            db.conn.execute(
                "INSERT INTO routine_blocks(group_id,weekday,start_min,end_min,title,detail,color) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![b.group, weekday, b.start, b.end, b.title, b.detail, b.color],
            )?;
        }
        return Ok(Vec::new());
    }
    remove(db, there)
}

fn remove(db: &mut Db, blocks: Vec<Block>) -> Result<Vec<Block>> {
    let tx = db.conn.transaction()?;
    for b in &blocks {
        tx.execute("DELETE FROM routine_blocks WHERE id = ?1", [b.id])?;
    }
    tx.commit()?;
    Ok(blocks)
}

/// Delete the block (with `all`, on every day it repeats). Returns what was deleted.
pub fn delete(db: &mut Db, id: i64, all: bool) -> Result<Vec<Block>> {
    let Some(b) = get(db, id) else { return Ok(Vec::new()) };
    let gone = if all { group(db, b.group) } else { vec![b] };
    remove(db, gone)
}

/// Put blocks back exactly as they were (undo).
pub fn restore(db: &Db, blocks: &[Block]) -> Result<()> {
    blocks.iter().try_for_each(|b| put(db, b))
}

/// Replace the whole routine (undo of a reset).
pub fn replace_all(db: &mut Db, blocks: &[Block]) -> Result<()> {
    db.conn.execute("DELETE FROM routine_blocks", [])?;
    restore(db, blocks)
}

// --- base week ---------------------------------------------------------------------------

const MON_FRI: [i64; 5] = [0, 1, 2, 3, 4];
const GREEN: &str = "#4ade80";
const CYAN: &str = "#22d3ee";
const VIOLET: &str = "#c084fc";
const AMBER: &str = "#fbbf24";
const GREY: &str = "#94a3b8";

/// Start with the base week, once. Afterwards the routine is the user's, even if emptied.
pub fn ensure(db: &mut Db) -> Result<()> {
    if db.setting(SEEDED).is_none() {
        if list(db).is_empty() {
            reset(db)?;
        }
        db.set_setting(SEEDED, "1")?;
    }
    Ok(())
}

/// Back to the base week. Returns the routine as it was.
pub fn reset(db: &mut Db) -> Result<Vec<Block>> {
    let hm = |h: i64, m: i64| h * 60 + m;
    type Row<'a> = (i64, i64, &'a str, Option<&'a str>, Vec<(i64, &'a str)>);
    let every = |days: &[i64]| days.iter().map(|d| (*d, "")).collect::<Vec<_>>();
    let base: Vec<Row> = vec![
        (hm(7, 0), hm(8, 0), "Wake up, breakfast, no phone", Some(GREY), every(&MON_FRI)),
        (hm(8, 0), hm(9, 15), "Work out and shower", Some(GREEN), every(&[0, 2, 4])),
        (hm(8, 0), hm(9, 15), "Walk or slow morning", Some(GREEN), every(&[1, 3])),
        (hm(9, 30), hm(12, 30), "Work block 1", None, vec![
            (0, "Write script"),
            (1, "Record"),
            (2, "Pickups and voiceover"),
            (3, "Edit"),
            (4, "Final edit, thumbnail"),
        ]),
        (hm(12, 30), hm(13, 30), "Lunch", Some(AMBER), every(&MON_FRI)),
        (hm(13, 30), hm(16, 30), "Work block 2", None, vec![
            (0, "Finish script, title and thumbnail ideas"),
            (1, "Record"),
            (2, "Organize footage, send it for a rough cut or start one"),
            (3, "Edit"),
            (4, "Export, upload, pick next week's idea"),
        ]),
        (hm(16, 30), hm(21, 15), "Free time, dinner, chores", Some(CYAN), every(&MON_FRI)),
        (hm(21, 15), hm(22, 0), "Screens off, wind down, bed", Some(VIOLET), every(&MON_FRI)),
        (hm(9, 30), hm(11, 30), "Catch-up (optional)", None, vec![(6, "Up to 2 hours, or take it off")]),
    ];
    let old = list(db);
    let tx = db.conn.transaction()?;
    tx.execute("DELETE FROM routine_blocks", [])?;
    for (g, (start, end, title, color, days)) in base.into_iter().enumerate() {
        for (day, detail) in days {
            tx.execute(
                "INSERT INTO routine_blocks(group_id,weekday,start_min,end_min,title,detail,color) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![g as i64 + 1, day, start, end, title, detail, color],
            )?;
        }
    }
    tx.commit()?;
    Ok(old)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        let mut db = Db::open_in_memory().unwrap();
        ensure(&mut db).unwrap();
        db
    }
    fn find(db: &Db, day: i64, title: &str) -> Block {
        for_day(db, day).into_iter().find(|b| b.title == title).unwrap()
    }

    #[test]
    fn base_week_is_seeded_once() {
        let mut db = db();
        assert_eq!(list(&db).len(), 5 * 7 + 1);
        assert_eq!(for_day(&db, 5), vec![], "Saturday is off");
        for d in 0..5 {
            let day = for_day(&db, d);
            assert_eq!((day[0].start, day[6].end), (7 * 60, 22 * 60));
            assert!(day.windows(2).all(|w| w[0].end <= w[1].start), "no overlaps");
        }
        assert_eq!(find(&db, 3, "Work block 1").detail, "Edit");
        for b in list(&db) {
            delete(&mut db, b.id, false).unwrap();
        }
        ensure(&mut db).unwrap();
        assert!(list(&db).is_empty(), "an emptied routine stays empty");
    }

    #[test]
    fn edits_apply_to_all_days_or_one() {
        let mut db = db();
        let tue = find(&db, 1, "Lunch");
        let old = set_start(&mut db, tue.id, 780, true).unwrap();
        assert_eq!(old.len(), 5);
        assert!((0..5).all(|d| find(&db, d, "Lunch").start == 780 && find(&db, d, "Lunch").end == 840));
        restore(&db, &old).unwrap();
        assert_eq!(find(&db, 4, "Lunch").start, 750);

        // One day only: that block becomes its own and later "all" edits leave it alone.
        let undo = set_title(&mut db, tue.id, "Dentist", false).unwrap();
        let mon = find(&db, 0, "Lunch");
        assert_eq!(days(&db, &mon), vec![0, 2, 3, 4]);
        set_title(&mut db, mon.id, "Food", true).unwrap();
        assert_eq!(get(&db, tue.id).unwrap().title, "Dentist");
        restore(&db, &undo).unwrap();
        assert_eq!(days(&db, &get(&db, tue.id).unwrap()).len(), 5);
    }

    #[test]
    fn details_stay_per_day() {
        let mut db = db();
        let b = find(&db, 0, "Work block 1");
        set_detail(&db, b.id, "Outline").unwrap();
        set_color(&mut db, b.id, Some(GREEN), true).unwrap();
        assert_eq!(find(&db, 0, "Work block 1").detail, "Outline");
        assert_eq!(find(&db, 1, "Work block 1").detail, "Record");
        assert_eq!(find(&db, 1, "Work block 1").color.as_deref(), Some(GREEN));
    }

    #[test]
    fn moving_to_another_day_moves_one_block() {
        let mut db = db();
        let b = find(&db, 4, "Work block 2");
        let old = place(&mut db, b.id, 5, 600, 780, true).unwrap();
        assert_eq!(old.len(), 1);
        assert_eq!(for_day(&db, 5).len(), 1);
        assert_eq!(days(&db, &find(&db, 0, "Work block 2")), vec![0, 1, 2, 3]);
        assert!(place(&mut db, b.id, 5, 800, 700, false).is_err());
        assert_eq!(set_end(&mut db, b.id, 0, false).unwrap().len(), 1);
        assert_eq!(get(&db, b.id).unwrap().end, 1440);
    }

    #[test]
    fn repeat_on_days_delete_and_reset() {
        let mut db = db();
        let b = find(&db, 0, "Lunch");
        set_day(&mut db, b.id, 5, true).unwrap();
        set_day(&mut db, b.id, 5, true).unwrap();
        assert_eq!(for_day(&db, 5).len(), 1);
        assert_eq!(set_day(&mut db, b.id, 2, false).unwrap().len(), 1);
        assert_eq!(days(&db, &b), vec![0, 1, 3, 4, 5]);
        let gone = delete(&mut db, b.id, true).unwrap();
        assert_eq!(gone.len(), 5);
        let before = list(&db);
        assert_eq!(reset(&mut db).unwrap(), before);
        assert_eq!(list(&db).len(), 36);
        replace_all(&mut db, &before).unwrap();
        assert_eq!(list(&db), before);
    }

    #[test]
    fn labels_and_bad_ends() {
        let mut db = db();
        let b = find(&db, 0, "Lunch");
        assert_eq!(b.time_label(true), "12:30 – 1:30 PM");
        assert!(set_end(&mut db, b.id, 3 * 60, false).is_err());
        assert_eq!(get(&db, b.id), Some(b));
    }
}
