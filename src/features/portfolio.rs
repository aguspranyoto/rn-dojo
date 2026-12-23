//! 3 Production-Grade Portfolio Projects (100% Free Firebase Spark Stack) and their checklists.

use topcoat::{Result, context::Cx, router::error::RouterErrorExt};

use crate::db::db;

#[derive(Debug, Clone, toasty::Model)]
pub struct PortfolioProject {
    #[key]
    #[auto]
    pub id: u64,

    pub slug: String,
    pub sort_order: u32,
    pub title: String,
    pub tagline: String,
    pub tier: String,
    /// One of: "not_started", "in_progress", "shipped"
    pub status: String,
    pub problem_statement: String,
    pub firebase_architecture: String,
    /// Newline-separated native capabilities.
    pub native_features: String,
    pub github_url: String,
    pub apk_url: String,
    pub notes: String,
}

#[derive(Debug, Clone, toasty::Model)]
pub struct ProjectMilestone {
    #[key]
    #[auto]
    pub id: u64,

    pub project_slug: String,
    pub sort_order: u32,
    pub category: String,
    pub title: String,
    pub detail: String,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct ProjectWithMilestones {
    pub project: PortfolioProject,
    pub milestones: Vec<ProjectMilestone>,
    pub done_count: usize,
    pub total_count: usize,
    pub percent: usize,
}

impl PortfolioProject {
    pub async fn list_all(cx: &Cx) -> Result<Vec<Self>> {
        let mut projects = Self::all()
            .order_by(Self::fields().sort_order().asc())
            .exec(&mut db(cx))
            .await?;
        projects.sort_by_key(|p| (p.sort_order, p.id));
        Ok(projects)
    }

    pub async fn list_with_milestones(cx: &Cx) -> Result<Vec<ProjectWithMilestones>> {
        let projects = Self::list_all(cx).await?;
        let mut all_milestones = ProjectMilestone::all()
            .order_by(ProjectMilestone::fields().sort_order().asc())
            .exec(&mut db(cx))
            .await?;
        all_milestones.sort_by_key(|m| (m.sort_order, m.id));

        Ok(projects
            .into_iter()
            .map(|project| {
                let milestones: Vec<ProjectMilestone> = all_milestones
                    .iter()
                    .filter(|m| m.project_slug == project.slug)
                    .cloned()
                    .collect();
                let total_count = milestones.len();
                let done_count = milestones.iter().filter(|m| m.done).count();
                let percent = if total_count == 0 {
                    0
                } else {
                    (done_count * 100) / total_count
                };
                ProjectWithMilestones {
                    project,
                    milestones,
                    done_count,
                    total_count,
                    percent,
                }
            })
            .collect())
    }

    pub async fn get_with_milestones_or_404(cx: &Cx, id: u64) -> Result<ProjectWithMilestones> {
        let all = Self::list_with_milestones(cx).await?;
        Ok(all
            .into_iter()
            .find(|entry| entry.project.id == id)
            .ok_or_not_found()?)
    }

    pub async fn set_status(cx: &Cx, id: u64, status: &str) -> Result<()> {
        let valid = match status {
            "not_started" | "in_progress" | "shipped" => status,
            _ => return Ok(()),
        };
        let mut conn = db(cx);
        let mut project = Self::get_by_id(&mut conn, &id).await?;
        project.update().status(valid).exec(&mut conn).await?;
        Ok(())
    }

    pub async fn save_links_and_notes(
        cx: &Cx,
        id: u64,
        github_url: &str,
        apk_url: &str,
        notes: &str,
    ) -> Result<()> {
        let mut conn = db(cx);
        let mut project = Self::get_by_id(&mut conn, &id).await?;
        project
            .update()
            .github_url(github_url.trim())
            .apk_url(apk_url.trim())
            .notes(notes.trim())
            .exec(&mut conn)
            .await?;
        Ok(())
    }
}

impl ProjectMilestone {
    pub async fn toggle(cx: &Cx, id: u64) -> Result<()> {
        let mut conn = db(cx);
        let mut item = Self::get_by_id(&mut conn, &id).await?;
        let done = !item.done;
        item.update().done(done).exec(&mut conn).await?;
        Ok(())
    }
}
