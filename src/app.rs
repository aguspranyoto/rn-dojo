pub mod drills;
pub mod playground;
pub mod portfolio;
pub mod roadmap;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    font::{Font, fontsource::fontsource_font},
    icon::{icon, iconify::iconify_icon},
    router::{RouterBuilder, RouterBuilderDiscoverExt, Slot, href, layout, module_router, page},
    runtime::{Event, RuntimeLayer, Signal, link, procedure, shard, signal},
    tailwind,
    view::{View, attributes, class, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button, button_variants},
    card::{card, card_content, card_description, card_header, card_title},
    input::input,
};
use crate::features::{
    drills::GotchaDrill,
    portfolio::PortfolioProject,
    roadmap::RoadmapTopic,
    study::{StudyLog, today_iso_date},
};

/// The Geist font family, loaded from Fontsource.
const GEIST: Font = fontsource_font!(GEIST, weight: [400, 500, 600, 700], style: Normal);

/// Builds the application's router.
pub fn router() -> RouterBuilder {
    module_router!()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .layer(RuntimeLayer::new())
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    let nav_dashboard = href!(home);
    let nav_roadmap = href!(roadmap::page);
    let nav_portfolio = href!(portfolio::page);
    let nav_playground = href!(playground::page);
    let nav_drills = href!(drills::page);

    let active_dashboard = nav_dashboard.is_current(cx);
    let active_roadmap = nav_roadmap.is_current(cx);
    let active_portfolio = nav_portfolio.is_current(cx);
    let active_playground = nav_playground.is_current(cx);
    let active_drills = nav_drills.is_current(cx);

    Ok(view! {
        <!DOCTYPE html>
        <html lang="en" class="dark">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"RN Dojo · Web-to-React Native Mastery"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            <body class="min-h-screen bg-background text-foreground">
                <div class="min-h-screen flex flex-col">
                    <header class="sticky top-0 z-30 border-b border-border/80 bg-background/85 backdrop-blur-md">
                        <div class="mx-auto flex h-16 max-w-7xl items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
                            <div class="flex items-center gap-6">
                                link(
                                    href: href!(home),
                                    attrs: attributes! { class="flex items-center gap-2.5 text-foreground hover:opacity-90 transition-opacity" },
                                    <span class="flex size-8 items-center justify-center rounded-lg border border-cyan-500/30 bg-cyan-500/15 text-cyan-300">
                                        icon(data: iconify_icon!("lucide:smartphone"), attrs: attributes! { class="size-4" })
                                    </span>
                                    <span class="flex flex-col leading-tight">
                                        <span class="text-sm font-bold tracking-tight">"RN Dojo"</span>
                                        <span class="text-[11px] text-muted-foreground">"Expo + TS Mastery"</span>
                                    </span>
                                )
                                <nav class="hidden md:flex items-center gap-1" aria-label="Primary">
                                    link(
                                        href: href!(home),
                                        attrs: attributes! {
                                            class=(class!(
                                                "inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors",
                                                "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30" if active_dashboard else "text-muted-foreground hover:text-foreground hover:bg-foreground/5 border border-transparent"
                                            ))
                                        },
                                        icon(data: iconify_icon!("lucide:layout-dashboard"), attrs: attributes! { class="size-4" })
                                        "Dashboard"
                                    )
                                    link(
                                        href: href!(roadmap::page),
                                        attrs: attributes! {
                                            class=(class!(
                                                "inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors",
                                                "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30" if active_roadmap else "text-muted-foreground hover:text-foreground hover:bg-foreground/5 border border-transparent"
                                            ))
                                        },
                                        icon(data: iconify_icon!("lucide:map"), attrs: attributes! { class="size-4" })
                                        "Roadmap"
                                    )
                                    link(
                                        href: href!(portfolio::page),
                                        attrs: attributes! {
                                            class=(class!(
                                                "inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors",
                                                "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30" if active_portfolio else "text-muted-foreground hover:text-foreground hover:bg-foreground/5 border border-transparent"
                                            ))
                                        },
                                        icon(data: iconify_icon!("lucide:rocket"), attrs: attributes! { class="size-4" })
                                        "3 Portfolio Apps"
                                    )
                                    link(
                                        href: href!(playground::page),
                                        attrs: attributes! {
                                            class=(class!(
                                                "inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors",
                                                "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30" if active_playground else "text-muted-foreground hover:text-foreground hover:bg-foreground/5 border border-transparent"
                                            ))
                                        },
                                        icon(data: iconify_icon!("lucide:sliders-horizontal"), attrs: attributes! { class="size-4" })
                                        "Flexbox Lab"
                                    )
                                    link(
                                        href: href!(drills::page),
                                        attrs: attributes! {
                                            class=(class!(
                                                "inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors",
                                                "bg-cyan-500/15 text-cyan-300 border border-cyan-500/30" if active_drills else "text-muted-foreground hover:text-foreground hover:bg-foreground/5 border border-transparent"
                                            ))
                                        },
                                        icon(data: iconify_icon!("lucide:bug"), attrs: attributes! { class="size-4" })
                                        "Drills & Cheatsheet"
                                    )
                                </nav>
                            </div>
                            <div class="flex items-center gap-2">
                                badge(
                                    variant: BadgeVariant::Emerald,
                                    icon(data: iconify_icon!("lucide:database"), attrs: attributes! { class="size-3" })
                                    "Local SQLite"
                                )
                            </div>
                        </div>
                        <div class="flex md:hidden items-center gap-1 overflow-x-auto border-t border-border/60 px-4 py-2">
                            link(href: href!(home), attrs: attributes! { class="shrink-0 rounded-md px-2.5 py-1 text-xs font-medium text-muted-foreground hover:bg-foreground/5 hover:text-foreground" }, "Dashboard")
                            link(href: href!(roadmap::page), attrs: attributes! { class="shrink-0 rounded-md px-2.5 py-1 text-xs font-medium text-muted-foreground hover:bg-foreground/5 hover:text-foreground" }, "Roadmap")
                            link(href: href!(portfolio::page), attrs: attributes! { class="shrink-0 rounded-md px-2.5 py-1 text-xs font-medium text-muted-foreground hover:bg-foreground/5 hover:text-foreground" }, "Portfolio")
                            link(href: href!(playground::page), attrs: attributes! { class="shrink-0 rounded-md px-2.5 py-1 text-xs font-medium text-muted-foreground hover:bg-foreground/5 hover:text-foreground" }, "Flexbox")
                            link(href: href!(drills::page), attrs: attributes! { class="shrink-0 rounded-md px-2.5 py-1 text-xs font-medium text-muted-foreground hover:bg-foreground/5 hover:text-foreground" }, "Drills")
                        </div>
                    </header>

                    <main class="mx-auto w-full max-w-7xl flex-1 px-4 py-8 sm:px-6 lg:px-8">
                        (slot)
                    </main>
                </div>
            </body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let topics = RoadmapTopic::list_all(cx).await?;
    let roadmap_stats = RoadmapTopic::stats(&topics);
    let next_topic = RoadmapTopic::next_unfinished(&topics).cloned();

    let projects = PortfolioProject::list_with_milestones(cx).await?;
    let shipped_count = projects
        .iter()
        .filter(|p| p.project.status == "shipped")
        .count();
    let next_project_milestone = projects.iter().find_map(|p| {
        p.milestones
            .iter()
            .find(|m| !m.done)
            .map(|m| (p.project.id, p.project.title.clone(), m.clone()))
    });

    let drills = GotchaDrill::list_all(cx).await?;
    let drill_stats = GotchaDrill::stats(&drills);

    // Signals for the interactive Study Logger
    let revision = signal(cx, || 0u32);
    let today_default = today_iso_date();
    let log_date = signal(cx, move || today_default);
    let minutes_str = signal(cx, || "45".to_owned());
    let focus_area = signal(cx, || "Roadmap".to_owned());
    let note = signal(cx, String::new);

    let roadmap_width = format!("width: {}%;", roadmap_stats.percent);
    let gate_percent = (shipped_count * 100) / 3;
    let gate_width = format!("width: {gate_percent}%;");

    Ok(view! {
        <div class="space-y-8">
            // Top Hero Banner
            <div class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <div class="flex items-center gap-2 mb-2">
                        badge(variant: BadgeVariant::Cyan, "Web Dev -> React Native")
                        badge(variant: BadgeVariant::Neutral, "4–6 Week Plan · 100% Free Stack")
                    </div>
                    <h1 class="text-3xl font-bold tracking-tight sm:text-4xl">"RN Dojo Command Center"</h1>
                    <p class="mt-1.5 text-sm text-muted-foreground max-w-2xl">
                        "Translate 3 years of React, Next.js, TypeScript & Tailwind into production Expo mobile engineering — and ship 3 free-tier Firebase Spark portfolio apps."
                    </p>
                </div>
                <div class="flex flex-wrap gap-2">
                    link(
                        href: href!(roadmap::page),
                        attrs: attributes! { class=(button_variants(ButtonVariant::Primary, ButtonSize::Md)) },
                        icon(data: iconify_icon!("lucide:play"), attrs: attributes! { class="size-4" })
                        "Open Roadmap"
                    )
                    link(
                        href: href!(playground::page),
                        attrs: attributes! { class=(button_variants(ButtonVariant::Outline, ButtonSize::Md)) },
                        icon(data: iconify_icon!("lucide:smartphone"), attrs: attributes! { class="size-4" })
                        "Flexbox Lab"
                    )
                </div>
            </div>

            // Portfolio Graduation Gate Hero Card
            card(
                attrs: attributes! { class="border-cyan-500/30 bg-gradient-to-br from-card via-card to-cyan-950/20" },
                card_header(
                    <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                        <div>
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:trophy"), attrs: attributes! { class="size-5 text-amber-400" })
                                card_title(attrs: attributes! { class="text-lg" }, "Portfolio Graduation Gate")
                            </div>
                            card_description("Ship 3 production-grade Expo + TypeScript apps on the 100% free Firebase Spark Plan.")
                        </div>
                        <div class="flex items-center gap-3">
                            <span class="text-2xl font-bold tracking-tight text-cyan-300">
                                (shipped_count) "/3"
                            </span>
                            badge(
                                variant: if shipped_count >= 3 { BadgeVariant::Emerald } else { BadgeVariant::Amber },
                                if shipped_count >= 3 {
                                    "Graduated · Ready to Apply!"
                                } else {
                                    "Production Apps Shipped"
                                }
                            )
                        </div>
                    </div>
                    <div class="mt-3 h-2.5 w-full overflow-hidden rounded-full bg-foreground/10">
                        <div class="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400 transition-all" style=(gate_width)></div>
                    </div>
                )
                card_content(
                    <div class="grid gap-4 md:grid-cols-3">
                        for entry in &projects {
                            let pid = entry.project.id;
                            let bar_style = format!("width: {}%;", entry.percent);
                            let status_badge = match entry.project.status.as_str() {
                                "shipped" => BadgeVariant::Emerald,
                                "in_progress" => BadgeVariant::Cyan,
                                _ => BadgeVariant::Neutral,
                            };
                            let status_label = match entry.project.status.as_str() {
                                "shipped" => "Shipped",
                                "in_progress" => "Building",
                                _ => "Not Started",
                            };
                            link(
                                href: href!(portfolio::project_id::page, crate::app::portfolio::project_id::project_id: pid),
                                attrs: attributes! { class="group flex flex-col justify-between rounded-xl border border-border bg-background/50 p-4 transition-colors hover:border-cyan-500/40 hover:bg-background/80" },
                                <div>
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-xs font-medium text-muted-foreground">(&entry.project.tier)</span>
                                        badge(variant: status_badge, (status_label))
                                    </div>
                                    <h3 class="mt-2 font-semibold text-foreground group-hover:text-cyan-300 transition-colors">
                                        (&entry.project.title)
                                    </h3>
                                    <p class="mt-1 text-xs text-muted-foreground line-clamp-2">
                                        (&entry.project.tagline)
                                    </p>
                                </div>
                                <div class="mt-4">
                                    <div class="flex items-center justify-between text-xs text-muted-foreground mb-1.5">
                                        <span>"Readiness checklist"</span>
                                        <span class="font-medium text-foreground">(entry.done_count) "/" (entry.total_count)</span>
                                    </div>
                                    <div class="h-1.5 w-full overflow-hidden rounded-full bg-foreground/10">
                                        <div class="h-full rounded-full bg-cyan-400" style=(bar_style)></div>
                                    </div>
                                </div>
                            )
                        }
                    </div>
                )
            )

            // KPI Summary Grid + Quick Jumps
            <div class="grid gap-4 md:grid-cols-3">
                // Roadmap Progress
                card(
                    card_header(
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Roadmap Progress"</span>
                            icon(data: iconify_icon!("lucide:map"), attrs: attributes! { class="size-4 text-cyan-400" })
                        </div>
                        <div class="mt-1 flex items-baseline gap-2">
                            <span class="text-3xl font-bold">(roadmap_stats.percent) "%"</span>
                            <span class="text-xs text-muted-foreground">
                                "(" (roadmap_stats.done) "/" (roadmap_stats.total) " topics done)"
                            </span>
                        </div>
                    )
                    card_content(
                        <div class="h-2 w-full overflow-hidden rounded-full bg-foreground/10">
                            <div class="h-full rounded-full bg-cyan-400" style=(roadmap_width)></div>
                        </div>
                        <div class="mt-3 flex items-center justify-between text-xs text-muted-foreground">
                            <span>(roadmap_stats.in_progress) " in progress"</span>
                            <span>(roadmap_stats.todo) " remaining"</span>
                        </div>
                    )
                )

                // Gotcha Drills
                card(
                    card_header(
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Gotcha Drills"</span>
                            icon(data: iconify_icon!("lucide:bug"), attrs: attributes! { class="size-4 text-amber-400" })
                        </div>
                        <div class="mt-1 flex items-baseline gap-2">
                            <span class="text-3xl font-bold">(drill_stats.solved) "/" (drill_stats.total)</span>
                            <span class="text-xs text-muted-foreground">"bugs spotted"</span>
                        </div>
                    )
                    card_content(
                        <div class="flex items-center justify-between text-xs text-muted-foreground">
                            <span>"Missed attempts: " <strong class="text-rose-300">(drill_stats.total_missed)</strong></span>
                            link(
                                href: href!(drills::page),
                                attrs: attributes! { class="text-cyan-300 hover:underline font-medium" },
                                "Practice Drills ->"
                            )
                        </div>
                    )
                )

                // Quick Jump Next Action
                card(
                    card_header(
                        <div class="flex items-center justify-between">
                            <span class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Quick Jump"</span>
                            icon(data: iconify_icon!("lucide:zap"), attrs: attributes! { class="size-4 text-emerald-400" })
                        </div>
                        card_title(attrs: attributes! { class="mt-1 text-base" }, "Next Unfinished Step")
                    )
                    card_content(
                        <div class="space-y-2.5">
                            if let Some(topic) = &next_topic {
                                let tid = topic.id;
                                link(
                                    href: href!(roadmap::topic_id::page, crate::app::roadmap::topic_id::topic_id: tid),
                                    attrs: attributes! { class="flex items-center justify-between gap-2 rounded-lg border border-border bg-background/60 px-3 py-2 text-xs hover:border-cyan-500/40 transition-colors" },
                                    <div class="min-w-0">
                                        <span class="text-[10px] uppercase tracking-wider text-cyan-300 font-semibold">
                                            "Week " (topic.week) " · Roadmap"
                                        </span>
                                        <p class="truncate font-medium text-foreground">(&topic.title)</p>
                                    </div>
                                    icon(data: iconify_icon!("lucide:arrow-right"), attrs: attributes! { class="size-3.5 shrink-0 text-muted-foreground" })
                                )
                            } else {
                                <p class="text-xs text-emerald-300">"All roadmap topics completed!"</p>
                            }

                            if let Some((pid, proj_title, ms)) = &next_project_milestone {
                                let pid = *pid;
                                link(
                                    href: href!(portfolio::project_id::page, crate::app::portfolio::project_id::project_id: pid),
                                    attrs: attributes! { class="flex items-center justify-between gap-2 rounded-lg border border-border bg-background/60 px-3 py-2 text-xs hover:border-emerald-500/40 transition-colors" },
                                    <div class="min-w-0">
                                        <span class="text-[10px] uppercase tracking-wider text-emerald-300 font-semibold">
                                            (proj_title) " · Milestone"
                                        </span>
                                        <p class="truncate font-medium text-foreground">(&ms.title)</p>
                                    </div>
                                    icon(data: iconify_icon!("lucide:arrow-right"), attrs: attributes! { class="size-3.5 shrink-0 text-muted-foreground" })
                                )
                            } else {
                                <p class="text-xs text-emerald-300">"All portfolio milestones checked!"</p>
                            }
                        </div>
                    )
                )
            </div>

            // Study Streak & Study-Time Logger (Reactive Shard + SQLite Procedures)
            <div class="grid gap-6 lg:grid-cols-12">
                <div class="lg:col-span-5">
                    card(
                        card_header(
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:flame"), attrs: attributes! { class="size-5 text-amber-400" })
                                card_title("Log Study Session")
                            </div>
                            card_description("Track daily RN study blocks to keep your streak alive in SQLite.")
                        )
                        card_content(
                            <form
                                class="space-y-4"
                                @submit=$(async |e: Event| {
                                    e.prevent_default();
                                    log_study_session(
                                        log_date.get(),
                                        minutes_str.get(),
                                        focus_area.get(),
                                        note.get(),
                                    ).await;
                                    note.set("".to_owned());
                                    revision.increment();
                                })
                            >
                                <div class="flex flex-wrap gap-1.5">
                                    button(
                                        variant: ButtonVariant::Secondary,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! { type="button" @click=$(|_e: Event| minutes_str.set("25".to_owned())) },
                                        "25m Pomodoro"
                                    )
                                    button(
                                        variant: ButtonVariant::Secondary,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! { type="button" @click=$(|_e: Event| minutes_str.set("45".to_owned())) },
                                        "45m Deep Work"
                                    )
                                    button(
                                        variant: ButtonVariant::Secondary,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! { type="button" @click=$(|_e: Event| minutes_str.set("90".to_owned())) },
                                        "90m Build Sprint"
                                    )
                                </div>

                                <div class="grid grid-cols-2 gap-3">
                                    <div>
                                        <label class="mb-1 block text-xs font-medium text-muted-foreground">"Date"</label>
                                        input(attrs: attributes! {
                                            type="date"
                                            :value=$(log_date.get())
                                            @input=$(|e: Event| log_date.set(e.target.value))
                                        })
                                    </div>
                                    <div>
                                        <label class="mb-1 block text-xs font-medium text-muted-foreground">"Minutes"</label>
                                        input(attrs: attributes! {
                                            type="number"
                                            min="1"
                                            max="720"
                                            required=""
                                            :value=$(minutes_str.get())
                                            @input=$(|e: Event| minutes_str.set(e.target.value))
                                        })
                                    </div>
                                </div>

                                <div>
                                    <label class="mb-1 block text-xs font-medium text-muted-foreground">"Focus Area"</label>
                                    <select
                                        class="h-9 w-full rounded-lg border border-border bg-background px-3 text-sm text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring"
                                        :value=$(focus_area.get())
                                        @change=$(|e: Event| focus_area.set(e.target.value))
                                    >
                                        <option value="Roadmap">"Roadmap Study"</option>
                                        <option value="SplitSnap (App 1)">"SplitSnap (App 1)"</option>
                                        <option value="TrailPulse (App 2)">"TrailPulse (App 2)"</option>
                                        <option value="ShiftSync (App 3)">"ShiftSync (App 3)"</option>
                                        <option value="Flexbox Lab">"Flexbox Lab"</option>
                                        <option value="Gotcha Drills">"Gotcha Drills"</option>
                                    </select>
                                </div>

                                <div>
                                    <label class="mb-1 block text-xs font-medium text-muted-foreground">"Session Note (optional)"</label>
                                    input(attrs: attributes! {
                                        type="text"
                                        placeholder="e.g. Built Expo Router tabs & tested Android SafeArea"
                                        :value=$(note.get())
                                        @input=$(|e: Event| note.set(e.target.value))
                                    })
                                </div>

                                button(
                                    variant: ButtonVariant::Primary,
                                    attrs: attributes! { type="submit" class="w-full" },
                                    icon(data: iconify_icon!("lucide:plus"), attrs: attributes! { class="size-4" })
                                    "Log Study Time"
                                )
                            </form>
                        )
                    )
                </div>

                <div class="lg:col-span-7">
                    study_history_panel(revision: revision.clone())
                </div>
            </div>
        </div>
    })
}

#[shard]
pub async fn study_history_panel(cx: &Cx, revision: Signal<u32>) -> Result<impl View> {
    let _ = revision.get();
    let logs = StudyLog::list_recent(cx).await?;
    let summary = StudyLog::summarize(&logs);
    let hours = summary.total_minutes / 60;
    let rem_mins = summary.total_minutes % 60;

    Ok(view! {
        card(
            attrs: attributes! { class="h-full" },
            card_header(
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        card_title("Streak & Study Log")
                        card_description("Persisted in local SQLite (`data.db`).")
                    </div>
                    <div class="flex items-center gap-2">
                        badge(
                            variant: if summary.streak_days > 0 { BadgeVariant::Amber } else { BadgeVariant::Neutral },
                            icon(data: iconify_icon!("lucide:flame"), attrs: attributes! { class="size-3" })
                            (summary.streak_days) "d streak"
                        )
                        badge(
                            variant: BadgeVariant::Cyan,
                            icon(data: iconify_icon!("lucide:clock"), attrs: attributes! { class="size-3" })
                            (hours) "h " (rem_mins) "m total"
                        )
                    </div>
                </div>
            )
            card_content(
                if logs.is_empty() {
                    <div class="rounded-xl border border-dashed border-border p-8 text-center">
                        <p class="text-sm font-medium text-foreground">"No study sessions logged yet."</p>
                        <p class="mt-1 text-xs text-muted-foreground">
                            "Log your first 25-minute RN session on the left to start your daily streak!"
                        </p>
                    </div>
                } else {
                    <div class="space-y-2.5 max-h-80 overflow-y-auto pr-1">
                        for item in logs.iter().take(12) {
                            let id = item.id;
                            <div class="flex items-center justify-between gap-3 rounded-lg border border-border bg-background/50 px-3.5 py-2.5">
                                <div class="min-w-0 flex-1">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <span class="text-xs font-mono text-muted-foreground">(&item.log_date)</span>
                                        badge(variant: BadgeVariant::Violet, (&item.focus_area))
                                        <span class="text-xs font-semibold text-cyan-300">(item.minutes) " min"</span>
                                    </div>
                                    if !item.note.is_empty() {
                                        <p class="mt-1 truncate text-xs text-muted-foreground">(&item.note)</p>
                                    }
                                </div>
                                button(
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    attrs: attributes! {
                                        aria-label="Delete session"
                                        @click=$(async |_e: Event| {
                                            delete_study_session(id).await;
                                            revision.increment();
                                        })
                                    },
                                    icon(data: iconify_icon!("lucide:trash-2"), attrs: attributes! { class="size-3.5 text-muted-foreground hover:text-rose-400" })
                                )
                            </div>
                        }
                    </div>
                }
            )
        )
    })
}

#[procedure]
pub async fn log_study_session(
    cx: &Cx,
    log_date: String,
    minutes_str: String,
    focus_area: String,
    note: String,
) -> Result<()> {
    let minutes: u32 = minutes_str.trim().parse().unwrap_or(25);
    StudyLog::add(cx, &log_date, minutes, &focus_area, &note).await
}

#[procedure]
pub async fn delete_study_session(cx: &Cx, id: u64) -> Result<()> {
    StudyLog::remove(cx, id).await
}
