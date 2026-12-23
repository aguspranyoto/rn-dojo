use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{href, module_param, page},
    runtime::{Event, Signal, link, procedure, shard, signal},
    view::{View, attributes, class, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button},
    card::{card, card_content, card_description, card_header, card_title},
    input::input,
    textarea::textarea,
};
use crate::features::portfolio::{PortfolioProject, ProjectMilestone};

module_param!(pub project_id: u64 else bad_request);

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let id = *project_id(cx)?;
    let entry = PortfolioProject::get_with_milestones_or_404(cx, id).await?;

    let revision = signal(cx, || 0u32);
    let initial_status = entry.project.status.clone();
    let status_sig = signal(cx, move || initial_status);
    let initial_gh = entry.project.github_url.clone();
    let github_sig = signal(cx, move || initial_gh);
    let initial_apk = entry.project.apk_url.clone();
    let apk_sig = signal(cx, move || initial_apk);
    let initial_notes = entry.project.notes.clone();
    let notes_sig = signal(cx, move || initial_notes);
    let saved_banner = signal(cx, || false);

    let arch_lines: Vec<String> = entry
        .project
        .firebase_architecture
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();

    let native_lines: Vec<String> = entry
        .project
        .native_features
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();

    Ok(view! {
        <div class="space-y-6">
            // Top bar
            <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                link(
                    href: href!(super::page),
                    attrs: attributes! { class="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground transition-colors" },
                    icon(data: iconify_icon!("lucide:arrow-left"), attrs: attributes! { class="size-4" })
                    "Back to 3 Portfolio Apps"
                )
                <div class="flex items-center gap-1.5 rounded-lg border border-border bg-card p-1">
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "not_started" { "bg-foreground/15 text-foreground" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("not_started".to_owned());
                                update_project_status(id, "not_started".to_owned()).await;
                            })
                        },
                        "Planned"
                    )
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "in_progress" { "bg-amber-500/20 text-amber-300" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("in_progress".to_owned());
                                update_project_status(id, "in_progress".to_owned()).await;
                            })
                        },
                        "Building"
                    )
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "shipped" { "bg-emerald-500/20 text-emerald-300" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("shipped".to_owned());
                                update_project_status(id, "shipped".to_owned()).await;
                            })
                        },
                        "Shipped ✓"
                    )
                </div>
            </div>

            // Hero Header
            <div>
                <div class="flex flex-wrap items-center gap-2 mb-2">
                    badge(variant: BadgeVariant::Cyan, (&entry.project.tier))
                    badge(variant: BadgeVariant::Emerald, "100% Free Firebase Spark")
                </div>
                <h1 class="text-3xl font-bold tracking-tight">(&entry.project.title)</h1>
                <p class="mt-1.5 text-sm text-muted-foreground max-w-3xl">(&entry.project.tagline)</p>
            </div>

            // Problem Statement + Architecture + Native Features
            <div class="grid gap-5 lg:grid-cols-12">
                <div class="lg:col-span-7 space-y-5">
                    card(
                        card_header(
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:target"), attrs: attributes! { class="size-4 text-cyan-400" })
                                card_title("Problem Statement")
                            </div>
                        )
                        card_content(
                            <p class="text-sm leading-relaxed text-foreground/90">(&entry.project.problem_statement)</p>
                        )
                    )

                    card(
                        attrs: attributes! { class="border-emerald-500/30 bg-emerald-950/10" },
                        card_header(
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:flame"), attrs: attributes! { class="size-4 text-emerald-400" })
                                card_title("Free-Tier Firebase Spark Architecture")
                            </div>
                            card_description("Engineered to run completely free with zero credit card or Blaze upgrades.")
                        )
                        card_content(
                            <div class="space-y-2 text-sm text-foreground/90 leading-relaxed">
                                for line in arch_lines {
                                    <p>(line)</p>
                                }
                            </div>
                        )
                    )
                </div>

                <div class="lg:col-span-5">
                    card(
                        attrs: attributes! { class="h-full" },
                        card_header(
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:smartphone"), attrs: attributes! { class="size-4 text-violet-400" })
                                card_title("Required Native Features")
                            </div>
                            card_description("Real mobile capabilities that prove RN mastery beyond web views.")
                        )
                        card_content(
                            <ul class="space-y-2.5">
                                for feat in native_lines {
                                    <li class="flex items-start gap-2.5 rounded-lg border border-border/70 bg-background/50 px-3 py-2 text-xs text-foreground/90">
                                        icon(data: iconify_icon!("lucide:check-circle-2"), attrs: attributes! { class="size-4 shrink-0 text-cyan-400 mt-0.5" })
                                        <span>(feat)</span>
                                    </li>
                                }
                            </ul>
                        )
                    )
                </div>
            </div>

            // Interactive Production-Readiness Checklist (Shard)
            project_checklist_shard(project_id: id, revision: revision)

            // GitHub / APK Links & Personal Notes Form
            card(
                card_header(
                    <div class="flex items-center justify-between gap-2">
                        <div class="flex items-center gap-2">
                            icon(data: iconify_icon!("lucide:link"), attrs: attributes! { class="size-4 text-cyan-400" })
                            card_title("Repository, EAS APK Link & Build Notes")
                        </div>
                        <span class="text-xs font-medium text-emerald-300">
                            $(if saved_banner.get() { "Saved to SQLite ✓" } else { "" })
                        </span>
                    </div>
                    card_description("Store your GitHub repo URL, EAS Android APK build link, and implementation notes.")
                )
                card_content(
                    <form
                        class="space-y-4"
                        @submit=$(async |e: Event| {
                            e.prevent_default();
                            save_project_meta(
                                id,
                                github_sig.get(),
                                apk_sig.get(),
                                notes_sig.get(),
                            ).await;
                            saved_banner.set(true);
                        })
                    >
                        <div class="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label class="mb-1 block text-xs font-medium text-muted-foreground">"GitHub Repository URL"</label>
                                input(attrs: attributes! {
                                    type="url"
                                    placeholder="https://github.com/you/splitsnap"
                                    :value=$(github_sig.get())
                                    @input=$(|e: Event| {
                                        github_sig.set(e.target.value);
                                        saved_banner.set(false);
                                    })
                                })
                            </div>
                            <div>
                                <label class="mb-1 block text-xs font-medium text-muted-foreground">"EAS Preview APK / Demo Link"</label>
                                input(attrs: attributes! {
                                    type="url"
                                    placeholder="https://expo.dev/artifacts/eas/..."
                                    :value=$(apk_sig.get())
                                    @input=$(|e: Event| {
                                        apk_sig.set(e.target.value);
                                        saved_banner.set(false);
                                    })
                                })
                            </div>
                        </div>

                        <div>
                            <label class="mb-1 block text-xs font-medium text-muted-foreground">"Personal Architecture & Build Notes"</label>
                            textarea(attrs: attributes! {
                                rows="4"
                                placeholder="Log Firestore collection decisions, EAS build fixes, or demo script notes..."
                                :value=$(notes_sig.get())
                                @input=$(|e: Event| {
                                    notes_sig.set(e.target.value);
                                    saved_banner.set(false);
                                })
                            })
                        </div>

                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <div class="flex flex-wrap gap-2">
                                if !entry.project.github_url.is_empty() {
                                    <a
                                        href=(&entry.project.github_url)
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-1.5 text-xs text-cyan-300 hover:bg-foreground/5"
                                    >
                                        icon(data: iconify_icon!("lucide:external-link"), attrs: attributes! { class="size-3.5" })
                                        "Open GitHub"
                                    </a>
                                }
                                if !entry.project.apk_url.is_empty() {
                                    <a
                                        href=(&entry.project.apk_url)
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-1.5 text-xs text-emerald-300 hover:bg-foreground/5"
                                    >
                                        icon(data: iconify_icon!("lucide:download"), attrs: attributes! { class="size-3.5" })
                                        "Open APK Link"
                                    </a>
                                }
                            </div>
                            button(
                                variant: ButtonVariant::Primary,
                                attrs: attributes! { type="submit" },
                                icon(data: iconify_icon!("lucide:save"), attrs: attributes! { class="size-4" })
                                "Save Links & Notes"
                            )
                        </div>
                    </form>
                )
            )
        </div>
    })
}

#[shard]
pub async fn project_checklist_shard(
    cx: &Cx,
    project_id: u64,
    revision: Signal<u32>,
) -> Result<impl View> {
    let _ = revision.get();
    let entry = PortfolioProject::get_with_milestones_or_404(cx, project_id).await?;
    let bar_style = format!("width: {}%;", entry.percent);

    Ok(view! {
        card(
            card_header(
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div>
                        <div class="flex items-center gap-2">
                            icon(data: iconify_icon!("lucide:list-checks"), attrs: attributes! { class="size-5 text-cyan-400" })
                            card_title("Production-Readiness Checklist")
                        </div>
                        card_description("Check off each milestone as you build, harden, and ship.")
                    </div>
                    <div class="flex items-center gap-3">
                        <span class="text-sm font-semibold text-foreground">
                            (entry.done_count) "/" (entry.total_count) " (" (entry.percent) "%)"
                        </span>
                        <div class="h-2 w-32 overflow-hidden rounded-full bg-foreground/10">
                            <div class="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400" style=(bar_style)></div>
                        </div>
                    </div>
                </div>
            )
            card_content(
                <div class="space-y-2.5">
                    for ms in entry.milestones {
                        let mid = ms.id;
                        let done = ms.done;
                        let cat_variant = match ms.category.as_str() {
                            "Firebase Spark" => BadgeVariant::Emerald,
                            "Production Readiness" => BadgeVariant::Amber,
                            "Release & Portfolio" => BadgeVariant::Violet,
                            _ => BadgeVariant::Cyan,
                        };
                        <button
                            type="button"
                            class=(class!(
                                "w-full text-left flex items-start gap-3.5 rounded-xl border p-3.5 transition-colors cursor-pointer",
                                "border-emerald-500/35 bg-emerald-950/15" if done else "border-border bg-background/50 hover:border-cyan-500/40"
                            ))
                            @click=$(async |_e: Event| {
                                toggle_project_milestone(mid).await;
                                revision.increment();
                            })
                        >
                            <span class=(class!(
                                "mt-0.5 flex size-5 shrink-0 items-center justify-center rounded-md border transition-colors",
                                "border-emerald-400 bg-emerald-500 text-zinc-950" if done else "border-border bg-background"
                            ))>
                                if done {
                                    icon(data: iconify_icon!("lucide:check"), attrs: attributes! { class="size-3.5" })
                                }
                            </span>
                            <div class="min-w-0 flex-1">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class=(class!(
                                        "text-sm font-semibold",
                                        "line-through text-muted-foreground" if done else "text-foreground"
                                    ))>
                                        (&ms.title)
                                    </span>
                                    badge(variant: cat_variant, (&ms.category))
                                </div>
                                <p class="mt-1 text-xs text-muted-foreground">(&ms.detail)</p>
                            </div>
                        </button>
                    }
                </div>
            )
        )
    })
}

#[procedure]
pub async fn update_project_status(cx: &Cx, id: u64, status: String) -> Result<()> {
    PortfolioProject::set_status(cx, id, &status).await
}

#[procedure]
pub async fn toggle_project_milestone(cx: &Cx, id: u64) -> Result<()> {
    ProjectMilestone::toggle(cx, id).await
}

#[procedure]
pub async fn save_project_meta(
    cx: &Cx,
    id: u64,
    github_url: String,
    apk_url: String,
    notes: String,
) -> Result<()> {
    PortfolioProject::save_links_and_notes(cx, id, &github_url, &apk_url, &notes).await
}
