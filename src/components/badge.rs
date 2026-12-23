use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Cyan,
    Emerald,
    Amber,
    Rose,
    Violet,
}

impl BadgeVariant {
    fn classes(self) -> StaticClass {
        match self {
            Self::Neutral => class!("border-border bg-foreground/5 text-muted-foreground"),
            Self::Cyan => class!("border-cyan-500/30 bg-cyan-500/15 text-cyan-300"),
            Self::Emerald => class!("border-emerald-500/30 bg-emerald-500/15 text-emerald-300"),
            Self::Amber => class!("border-amber-500/30 bg-amber-500/15 text-amber-300"),
            Self::Rose => class!("border-rose-500/30 bg-rose-500/15 text-rose-300"),
            Self::Violet => class!("border-violet-500/30 bg-violet-500/15 text-violet-300"),
        }
    }
}

const BASE: StaticClass = class!(
    "inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium whitespace-nowrap"
);

#[component]
pub async fn badge(
    cx: &Cx,
    #[default] variant: BadgeVariant,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <span class=(class!(BASE, variant.classes(), attrs.remove("class"))) (attrs)>
            (child)
        </span>
    })
}
