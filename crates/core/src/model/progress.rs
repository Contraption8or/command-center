//! Numbers behind the Progress panel: what got finished, day by day and per project.

use crate::db::Db;
use chrono::{Duration, NaiveDate};
use std::collections::HashMap;

/// Tasks completed on each day of `from..=to`, including days with none.
pub fn done_by_day(db: &Db, from: NaiveDate, to: NaiveDate) -> Vec<(NaiveDate, i64)> {
    let mut found: HashMap<String, i64> = HashMap::new();
    if let Ok(mut stmt) = db.conn.prepare_cached(
        "SELECT substr(done_at, 1, 10), count(*) FROM tasks WHERE done_at IS NOT NULL AND substr(done_at, 1, 10) BETWEEN ?1 AND ?2 GROUP BY 1",
    ) {
        if let Ok(rows) = stmt.query_map([from.to_string(), to.to_string()], |r| Ok((r.get(0)?, r.get(1)?))) {
            found.extend(rows.flatten());
        }
    }
    let days = (to - from).num_days().max(0);
    (0..=days).map(|i| from + Duration::days(i)).map(|d| (d, found.get(&d.to_string()).copied().unwrap_or(0))).collect()
}

/// Tasks completed per project since `from`.
pub fn done_by_project(db: &Db, from: NaiveDate) -> HashMap<i64, i64> {
    let Ok(mut stmt) = db.conn.prepare_cached(
        "SELECT project_id, count(*) FROM tasks WHERE project_id IS NOT NULL AND substr(done_at, 1, 10) >= ?1 GROUP BY project_id",
    ) else {
        return HashMap::new();
    };
    stmt.query_map([from.to_string()], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{projects, tasks};

    #[test]
    fn counts_by_day_and_project() {
        let db = Db::open_in_memory().unwrap();
        let today = crate::time::today();
        let p = projects::add(&db, "P", "active").unwrap();
        let a = tasks::add(&db, "a", today, None, Some(p)).unwrap();
        let b = tasks::add(&db, "b", today, None, None).unwrap();
        tasks::add(&db, "open", today, None, Some(p)).unwrap();
        tasks::set_done(&db, a, true).unwrap();
        tasks::set_done(&db, b, true).unwrap();
        let days = done_by_day(&db, today - Duration::days(6), today);
        assert_eq!(days.len(), 7);
        assert_eq!((days[0].1, days[6]), (0, (today, 2)));
        let week = done_by_project(&db, today - Duration::days(6));
        assert_eq!(week.get(&p), Some(&1));
        assert!(done_by_project(&db, today + Duration::days(1)).is_empty());
    }
}
