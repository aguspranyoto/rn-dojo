pub mod project_id;

use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{href, page},
    runtime::{Event, Signal, link, procedure, shard, signal},
    view::{View, attributes, class, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button, button_variants},
    card::{card, card_content, card_description, card_footer, card_header, card_title},
};
use crate::features::portfolio::PortfolioProject;

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let revision = signal(cx, || 0u32);

    Ok(view! {
        <div class="space-y-6">
            <div>
                <div class="flex flex-wrap items-center gap-2 mb-1.5">
                    badge(variant: BadgeVariant::Emerald, "100% Free Firebase Spark Stack")
                    badge(variant: BadgeVariant::Cyan, "3 Progressive Production Apps")
                </div>
                <h1 class="text-3xl font-bold tracking-tight">"Portfolio Graduation Tracker"</h1>
                <p class="mt-1 text-sm text-muted-foreground max-w-3xl">
                    "Three real-world Expo + TypeScript apps engineered to run completely FREE on Firebase Spark (Auth, Firestore, Expo Push API, on-device media compression / Cloudinary free tier — zero mandatory Blaze billing)."
                </p>
            </div>

            // Free-Tier Guardrails Callout
            card(
                attrs: attributes! { class="border-emerald-500/30 bg-emerald-950/15" },
                card_content(
                    <div class="grid gap-4 sm:grid-cols-3 text-xs">
                        <div class="flex items-start gap-2.5">
                            icon(data: iconify_icon!("lucide:shield-check"), attrs: attributes! { class="size-4 shrink-0 text-emerald-400 mt-0.5" })
                            <div>
                                <p class="font-semibold text-foreground">"Firebase Spark Free Tier"</p>
                                <p class="mt-0.5 text-muted-foreground">"Auth (50K MAU) + Firestore (1 GiB, 50K reads / 20K writes daily) + strict client-side `firestore.rules`."</p>
                            </div>
                        </div>
                        <div class="flex items-start gap-2.5">
                            icon(data: iconify_icon!("lucide:image-down"), attrs: attributes! { class="size-4 shrink-0 text-cyan-400 mt-0.5" })
                            <div>
                                <p class="font-semibold text-foreground">"Zero Paid Storage / Functions"</p>
                                <p class="mt-0.5 text-muted-foreground">"Use `expo-image-manipulator` (<40KB base64 thumbs) or free Cloudinary unsigned uploads + Expo Push API."</p>
                            </div>
                        </div>
                        <div class="flex items-start gap-2.5">
                            icon(data: iconify_icon!("lucide:package-check"), attrs: attributes! { class="size-4 shrink-0 text-amber-400 mt-0.5" })
                            <div>
                                <p class="font-semibold text-foreground">"EAS Free Cloud APK Builds"</p>
                                <p class="mt-0.5 text-muted-foreground">"Ship installable Android `.apk` preview builds directly linked in your GitHub READMEs."</p>
                            </div>
                        </div>
                    </div>
                )
            )

            portfolio_grid(revision: revision)
        </div>
    })
}

#[shard]
pub async fn portfolio_grid(cx: &Cx, revision: Signal<u32>) -> Result<impl View> {
    let _ = revision.get();
    let projects = PortfolioProject::list_with_milestones(cx).await?;
    let shipped_count = projects
        .iter()
        .filter(|p| p.project.status == "shipped")
        .count();
    let gate_pct = (shipped_count * 100) / 3;
    let gate_style = format!("width: {gate_pct}%;");

    Ok(view! {
        <div class="space-y-6">
            // Gate bar
            <div class="flex flex-col gap-2 rounded-xl border border-border bg-card px-5 py-4 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex items-center gap-3">
                    icon(data: iconify_icon!("lucide:trophy"), attrs: attributes! { class="size-5 text-amber-400" })
                    <div>
                        <p class="text-sm font-semibold text-foreground">
                            "Graduation Gate: " (shipped_count) "/3 Production Apps Shipped"
                        </p>
                        <p class="text-xs text-muted-foreground">
                            "Mark each project as Shipped once its production-readiness checklist, EAS APK, and README are complete."
                        </p>
                    </div>
                </div>
                <div class="h-2.5 w-full sm:w-48 overflow-hidden rounded-full bg-foreground/10">
                    <div class="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400" style=(gate_style)></div>
                </div>
            </div>

            <div class="grid gap-6 lg:grid-cols-3">
                for entry in projects {
                    let pid = entry.project.id;
                    let is_ns = entry.project.status == "not_started";
                    let is_ip = entry.project.status == "in_progress";
                    let is_sh = entry.project.status == "shipped";
                    let bar_style = format!("width: {}%;", entry.percent);
                    let features: Vec<String> = entry
                        .project
                        .native_features
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .take(4)
                        .map(str::to_owned)
                        .collect();

                    card(
                        attrs: attributes! {
                            class=(class!(
                                "justify-between transition-colors",
                                "border-emerald-500/40 bg-emerald-950/10" if is_sh else "border-border"
                            ))
                        },
                        <div class="space-y-5">
                            card_header(
                                <div class="flex items-center justify-between gap-2">
                                    badge(variant: BadgeVariant::Cyan, (&entry.project.tier))
                                    if is_sh {
                                        badge(variant: BadgeVariant::Emerald, "Shipped ✓")
                                    } else if is_ip {
                                        badge(variant: BadgeVariant::Amber, "Building")
                                    } else {
                                        badge(variant: BadgeVariant::Neutral, "Planned")
                                    }
                                </div>
                                card_title(attrs: attributes! { class="mt-2 text-xl" }, (&entry.project.title))
                                card_description((&entry.project.tagline))
                            )
                            card_content(
                                <div class="space-y-4">
                                    // Progress
                                    <div>
                                        <div class="flex items-center justify-between text-xs mb-1.5">
                                            <span class="text-muted-foreground">"Production readiness"</span>
                                            <span class="font-semibold text-foreground">
                                                (entry.done_count) "/" (entry.total_count) " (" (entry.percent) "%)"
                                            </span>
                                        </div>
                                        <div class="h-2 w-full overflow-hidden rounded-full bg-foreground/10">
                                            <div class="h-full rounded-full bg-cyan-400" style=(bar_style)></div>
                                        </div>
                                    </div>

                                    // Native features preview
                                    <div>
                                        <p class="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground mb-2">"Key Native APIs"</p>
                                        <ul class="space-y-1.5">
                                            for feat in features {
                                                <li class="flex items-start gap-2 text-xs text-foreground/85">
                                                    icon(data: iconify_icon!("lucide:cpu"), attrs: attributes! { class="size-3.5 shrink-0 text-cyan-400 mt-0.5" })
                                                    <span>(feat)</span>
                                                </li>
                                            }
                                        </ul>
                                    </div>

                                    // Quick Status Pills
                                    <div class="flex items-center gap-1 rounded-lg border border-border bg-background/60 p-1">
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("flex-1 h-7 text-xs", "bg-foreground/15 text-foreground" if is_ns else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_project_status(pid, "not_started".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Planned"
                                        )
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("flex-1 h-7 text-xs", "bg-amber-500/20 text-amber-300" if is_ip else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_project_status(pid, "in_progress".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Building"
                                        )
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("flex-1 h-7 text-xs", "bg-emerald-500/20 text-emerald-300" if is_sh else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_project_status(pid, "shipped".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Shipped"
                                        )
                                    </div>
                                </div>
                            )
                        </div>
                        card_footer(
                            attrs: attributes! { class="flex-col items-stretch gap-2 pt-2" },
                            link(
                                href: href!(project_id::page, project_id: pid),
                                attrs: attributes! { class=(class!(button_variants(ButtonVariant::Primary, ButtonSize::Md), "w-full")) },
                                "Open Blueprint & Checklist"
                                icon(data: iconify_icon!("lucide:arrow-right"), attrs: attributes! { class="size-4" })
                            )
                            <div class="flex items-center justify-between text-[11px] text-muted-foreground px-1">
                                <span>
                                    if !entry.project.github_url.is_empty() {
                                        "GitHub linked ✓"
                                    } else {
                                        "GitHub URL pending"
                                    }
                                </span>
                                <span>
                                    if !entry.project.apk_url.is_empty() {
                                        "APK linked ✓"
                                    } else {
                                        "EAS APK pending"
                                    }
                                </span>
                            </div>
                        )
                    )
                }
            </div>
        </div>
    })
}

#[procedure]
pub async fn set_project_status(cx: &Cx, id: u64, status: String) -> Result<()> {
    PortfolioProject::set_status(cx, id, &status).await
}
