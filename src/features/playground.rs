//! Saveable React Native Flexbox Playground presets persisted in SQLite.

use topcoat::{Result, context::Cx};

use crate::db::db;

#[derive(Debug, Clone, toasty::Model)]
pub struct FlexPreset {
    #[key]
    #[auto]
    pub id: u64,

    pub name: String,
    pub flex_direction: String,
    pub justify_content: String,
    pub align_items: String,
    pub gap: u32,
    pub padding: u32,
    pub safe_area: bool,
    pub item_count: u32,
    pub item_flex_one: bool,
}

impl FlexPreset {
    pub async fn list_all(cx: &Cx) -> Result<Vec<Self>> {
        let items = Self::all()
            .order_by(Self::fields().id().asc())
            .exec(&mut db(cx))
            .await?;
        Ok(items)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn save(
        cx: &Cx,
        name: &str,
        flex_direction: &str,
        justify_content: &str,
        align_items: &str,
        gap: u32,
        padding: u32,
        safe_area: bool,
        item_count: u32,
        item_flex_one: bool,
    ) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(());
        }
        let flex_direction = match flex_direction {
            "column" | "row" | "column-reverse" | "row-reverse" => flex_direction,
            _ => "column",
        };
        let justify_content = match justify_content {
            "flex-start" | "center" | "flex-end" | "space-between" | "space-around"
            | "space-evenly" => justify_content,
            _ => "flex-start",
        };
        let align_items = match align_items {
            "stretch" | "flex-start" | "center" | "flex-end" => align_items,
            _ => "stretch",
        };
        toasty::create!(FlexPreset {
            name: name.to_owned(),
            flex_direction: flex_direction.to_owned(),
            justify_content: justify_content.to_owned(),
            align_items: align_items.to_owned(),
            gap: gap.min(48),
            padding: padding.min(48),
            safe_area,
            item_count: item_count.clamp(2, 6),
            item_flex_one,
        })
        .exec(&mut db(cx))
        .await?;
        Ok(())
    }

    pub async fn remove(cx: &Cx, id: u64) -> Result<()> {
        Self::filter_by_id(id).delete().exec(&mut db(cx)).await?;
        Ok(())
    }
}
