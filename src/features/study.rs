//! Study-time sessions and daily streak tracking, persisted in SQLite.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use topcoat::{Result, context::Cx};

use crate::db::db;

#[derive(Debug, Clone, toasty::Model)]
pub struct StudyLog {
    #[key]
    #[auto]
    pub id: u64,

    /// ISO date string: YYYY-MM-DD
    pub log_date: String,
    pub minutes: u32,
    pub focus_area: String,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct StudySummary {
    pub total_minutes: u32,
    pub session_count: usize,
    pub streak_days: u32,
    pub today_minutes: u32,
    pub today_iso: String,
}

impl StudyLog {
    pub async fn list_recent(cx: &Cx) -> Result<Vec<Self>> {
        let mut logs = Self::all()
            .order_by(Self::fields().id().desc())
            .exec(&mut db(cx))
            .await?;
        logs.sort_by(|a, b| b.log_date.cmp(&a.log_date).then_with(|| b.id.cmp(&a.id)));
        Ok(logs)
    }

    pub async fn add(cx: &Cx, log_date: &str, minutes: u32, focus_area: &str, note: &str) -> Result<()> {
        let minutes = minutes.clamp(1, 720);
        let date = if parse_iso_days(log_date.trim()).is_some() {
            log_date.trim().to_owned()
        } else {
            today_iso_date()
        };
        let area = if focus_area.trim().is_empty() {
            "Roadmap".to_owned()
        } else {
            focus_area.trim().to_owned()
        };
        toasty::create!(StudyLog {
            log_date: date,
            minutes,
            focus_area: area,
            note: note.trim().to_owned(),
        })
        .exec(&mut db(cx))
        .await?;
        Ok(())
    }

    pub async fn remove(cx: &Cx, id: u64) -> Result<()> {
        Self::filter_by_id(id).delete().exec(&mut db(cx)).await?;
        Ok(())
    }

    pub fn summarize(logs: &[Self]) -> StudySummary {
        let today_iso = today_iso_date();
        let today_days = parse_iso_days(&today_iso).unwrap_or(0);
        let total_minutes: u32 = logs.iter().map(|l| l.minutes).sum();
        let today_minutes: u32 = logs
            .iter()
            .filter(|l| l.log_date == today_iso)
            .map(|l| l.minutes)
            .sum();

        let days_set: BTreeSet<i64> = logs
            .iter()
            .filter_map(|l| parse_iso_days(&l.log_date))
            .collect();

        // Count consecutive days ending at today, or ending at yesterday if nothing logged yet today.
        let mut streak_days = 0u32;
        let mut cursor = if days_set.contains(&today_days) {
            today_days
        } else if days_set.contains(&(today_days - 1)) {
            today_days - 1
        } else {
            i64::MIN
        };

        if cursor != i64::MIN {
            while days_set.contains(&cursor) {
                streak_days += 1;
                cursor -= 1;
            }
        }

        StudySummary {
            total_minutes,
            session_count: logs.len(),
            streak_days,
            today_minutes,
            today_iso,
        }
    }
}

/// Returns current UTC date formatted as YYYY-MM-DD (Howard Hinnant algorithm).
pub fn today_iso_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    days_to_iso(days)
}

fn days_to_iso(z: i64) -> String {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
}

fn parse_iso_days(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = y - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = (if m > 2 { m - 3 } else { m + 9 }) as u64;
    let doy = (153 * mp + 2) / 5 + (d as u64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + (doe as i64) - 719_468)
}
