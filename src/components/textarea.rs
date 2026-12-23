use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, StaticClass, View, class, component, view},
};

const TEXTAREA: StaticClass = class!(
    "min-h-24 w-full rounded-lg border border-border bg-background/60 px-3 py-2",
    "text-sm text-foreground transition-colors outline-none",
    "placeholder:text-muted-foreground",
    "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2",
    "focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50",
);

#[component]
pub async fn textarea(cx: &Cx, #[default] mut attrs: Attributes) -> Result<impl View> {
    Ok(view! { <textarea class=(class!(TEXTAREA, attrs.remove("class"))) (attrs)></textarea> })
}
