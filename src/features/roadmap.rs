//! 4–6 Week Web-to-RN Roadmap topics, persisted in SQLite via Toasty.

use topcoat::{Result, context::Cx, router::error::RouterErrorExt};

use crate::db::db;

#[derive(Debug, Clone, toasty::Model)]
pub struct RoadmapTopic {
    #[key]
    #[auto]
    pub id: u64,

    pub slug: String,
    pub week: u32,
    pub sort_order: u32,
    pub category: String,
    pub title: String,
    pub summary: String,
    /// One of: "todo", "in_progress", "done"
    pub status: String,
    pub est_minutes: u32,
    pub web_code: String,
    pub rn_code: String,
    /// Newline-separated key gotchas for React web developers.
    pub gotchas: String,
    /// Personal editable notes persisted in SQLite.
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct RoadmapStats {
    pub total: usize,
    pub done: usize,
    pub in_progress: usize,
    pub todo: usize,
    pub percent: usize,
}

impl RoadmapTopic {
    pub async fn list_all(cx: &Cx) -> Result<Vec<Self>> {
        let mut items = Self::all()
            .order_by(Self::fields().sort_order().asc())
            .exec(&mut db(cx))
            .await?;
        items.sort_by_key(|t| (t.week, t.sort_order, t.id));
        Ok(items)
    }

    pub async fn get_by_id_or_404(cx: &Cx, id: u64) -> Result<Self> {
        let items = Self::list_all(cx).await?;
        Ok(items.into_iter().find(|t| t.id == id).ok_or_not_found()?)
    }

    pub fn stats(items: &[Self]) -> RoadmapStats {
        let total = items.len();
        let done = items.iter().filter(|t| t.status == "done").count();
        let in_progress = items.iter().filter(|t| t.status == "in_progress").count();
        let todo = total.saturating_sub(done + in_progress);
        let percent = if total == 0 {
            0
        } else {
            (done * 100) / total
        };
        RoadmapStats {
            total,
            done,
            in_progress,
            todo,
            percent,
        }
    }

    pub fn next_unfinished(items: &[Self]) -> Option<&Self> {
        items
            .iter()
            .find(|t| t.status == "in_progress")
            .or_else(|| items.iter().find(|t| t.status == "todo"))
    }

    pub async fn set_status(cx: &Cx, id: u64, status: &str) -> Result<()> {
        let valid = match status {
            "todo" | "in_progress" | "done" => status,
            _ => return Ok(()),
        };
        let mut conn = db(cx);
        let mut topic = Self::get_by_id(&mut conn, &id).await?;
        topic.update().status(valid).exec(&mut conn).await?;
        Ok(())
    }

    pub async fn save_notes(cx: &Cx, id: u64, notes: &str) -> Result<()> {
        let mut conn = db(cx);
        let mut topic = Self::get_by_id(&mut conn, &id).await?;
        topic.update().notes(notes.trim()).exec(&mut conn).await?;
        Ok(())
    }
}
