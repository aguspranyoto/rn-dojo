pub mod topic_id;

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
    button::{ButtonSize, ButtonVariant, button},
    card::{card, card_content},
    input::input,
};
use crate::features::roadmap::RoadmapTopic;

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let status_filter = signal(cx, || "all".to_owned());
    let week_filter = signal(cx, || 0u32);
    let query = signal(cx, String::new);
    let revision = signal(cx, || 0u32);

    Ok(view! {
        <div class="space-y-6">
            <div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <div class="flex items-center gap-2 mb-1.5">
                        badge(variant: BadgeVariant::Cyan, "4–6 Week Curriculum")
                        badge(variant: BadgeVariant::Neutral, "18 Hands-On Topics")
                    </div>
                    <h1 class="text-3xl font-bold tracking-tight">"Web-to-React Native Roadmap"</h1>
                    <p class="mt-1 text-sm text-muted-foreground">
                        "Filter by status or week, cycle progress in one click, and open any topic for side-by-side Web vs. RN code, gotchas, and personal notes."
                    </p>
                </div>
            </div>

            // Filter Controls
            card(
                card_content(
                    <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                        <div class="flex flex-wrap items-center gap-1.5">
                            <span class="mr-1 text-xs font-medium text-muted-foreground">"Status:"</span>
                            button(
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    :class=$(if status_filter.get() == "all" { "border-cyan-500/50 bg-cyan-500/15 text-cyan-300" } else { "" })
                                    @click=$(|_e: Event| status_filter.set("all".to_owned()))
                                },
                                "All"
                            )
                            button(
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    :class=$(if status_filter.get() == "todo" { "border-cyan-500/50 bg-cyan-500/15 text-cyan-300" } else { "" })
                                    @click=$(|_e: Event| status_filter.set("todo".to_owned()))
                                },
                                "Todo"
                            )
                            button(
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    :class=$(if status_filter.get() == "in_progress" { "border-amber-500/50 bg-amber-500/15 text-amber-300" } else { "" })
                                    @click=$(|_e: Event| status_filter.set("in_progress".to_owned()))
                                },
                                "In Progress"
                            )
                            button(
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    :class=$(if status_filter.get() == "done" { "border-emerald-500/50 bg-emerald-500/15 text-emerald-300" } else { "" })
                                    @click=$(|_e: Event| status_filter.set("done".to_owned()))
                                },
                                "Done"
                            )
                        </div>

                        <div class="flex flex-wrap items-center gap-2">
                            <div class="flex flex-wrap items-center gap-1">
                                for w in 0u32..=6u32 {
                                    let label = if w == 0 { "All Wks".to_owned() } else { format!("W{w}") };
                                    button(
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! {
                                            :class=$(if week_filter.get() == w { "bg-foreground/15 text-foreground" } else { "text-muted-foreground" })
                                            @click=$(|_e: Event| week_filter.set(w))
                                        },
                                        (label)
                                    )
                                }
                            </div>
                            <div class="w-full sm:w-56">
                                input(attrs: attributes! {
                                    type="search"
                                    placeholder="Search topics..."
                                    :value=$(query.get())
                                    @input=$(|e: Event| query.set(e.target.value))
                                })
                            </div>
                        </div>
                    </div>
                )
            )

            roadmap_list(
                status_filter: $(status_filter.get()),
                week_filter: $(week_filter.get()),
                query: $(query.get()),
                revision: revision
            )
        </div>
    })
}

#[shard]
pub async fn roadmap_list(
    cx: &Cx,
    status_filter: String,
    week_filter: u32,
    query: String,
    revision: Signal<u32>,
) -> Result<impl View> {
    let _ = revision.get();
    let all_topics = RoadmapTopic::list_all(cx).await?;
    let stats = RoadmapTopic::stats(&all_topics);
    let q = query.trim().to_lowercase();

    let filtered: Vec<RoadmapTopic> = all_topics
        .into_iter()
        .filter(|t| status_filter == "all" || t.status == status_filter)
        .filter(|t| week_filter == 0 || t.week == week_filter)
        .filter(|t| {
            q.is_empty()
                || t.title.to_lowercase().contains(&q)
                || t.summary.to_lowercase().contains(&q)
                || t.category.to_lowercase().contains(&q)
        })
        .collect();

    let pct_style = format!("width: {}%;", stats.percent);

    Ok(view! {
        <div class="space-y-4">
            // Progress Bar Strip
            <div class="flex flex-col gap-2 rounded-xl border border-border bg-card/70 px-4 py-3 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex flex-wrap items-center gap-3 text-xs">
                    <span class="font-semibold text-foreground">(stats.percent) "% Complete"</span>
                    <span class="text-emerald-300">(stats.done) " done"</span>
                    <span class="text-amber-300">(stats.in_progress) " in progress"</span>
                    <span class="text-muted-foreground">(stats.todo) " todo"</span>
                    <span class="text-muted-foreground">"· Showing " (filtered.len()) " topics"</span>
                </div>
                <div class="h-2 w-full sm:w-56 overflow-hidden rounded-full bg-foreground/10">
                    <div class="h-full rounded-full bg-gradient-to-r from-cyan-400 to-emerald-400" style=(pct_style)></div>
                </div>
            </div>

            if filtered.is_empty() {
                <div class="rounded-xl border border-dashed border-border p-10 text-center">
                    <p class="text-sm font-medium text-foreground">"No topics match your current filters."</p>
                    <p class="mt-1 text-xs text-muted-foreground">"Try switching Status to All or clearing the search box."</p>
                </div>
            } else {
                <div class="grid gap-3">
                    for topic in filtered {
                        let id = topic.id;
                        let is_todo = topic.status == "todo";
                        let is_prog = topic.status == "in_progress";
                        let is_done = topic.status == "done";
                        let has_notes = !topic.notes.trim().is_empty();

                        <div class=(class!(
                            "rounded-xl border bg-card p-4 transition-colors",
                            "border-emerald-500/30 bg-emerald-950/10" if is_done else "border-border hover:border-cyan-500/30"
                        ))>
                            <div class="flex flex-col gap-4 md:flex-row md:items-start md:justify-between">
                                <div class="min-w-0 flex-1 space-y-2">
                                    <div class="flex flex-wrap items-center gap-2">
                                        badge(variant: BadgeVariant::Cyan, "Week " (topic.week))
                                        badge(variant: BadgeVariant::Neutral, (&topic.category))
                                        <span class="inline-flex items-center gap-1 text-xs text-muted-foreground">
                                            icon(data: iconify_icon!("lucide:clock"), attrs: attributes! { class="size-3" })
                                            (topic.est_minutes) "m"
                                        </span>
                                        if has_notes {
                                            badge(
                                                variant: BadgeVariant::Violet,
                                                icon(data: iconify_icon!("lucide:notebook-pen"), attrs: attributes! { class="size-3" })
                                                "Notes"
                                            )
                                        }
                                    </div>

                                    link(
                                        href: href!(topic_id::page, topic_id: id),
                                        attrs: attributes! { class="block group" },
                                        <h2 class="text-base font-semibold text-foreground group-hover:text-cyan-300 transition-colors">
                                            (&topic.title)
                                        </h2>
                                        <p class="mt-1 text-sm text-muted-foreground">
                                            (&topic.summary)
                                        </p>
                                    )
                                </div>

                                <div class="flex shrink-0 flex-wrap items-center gap-2">
                                    <div class="inline-flex rounded-lg border border-border bg-background/60 p-0.5">
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("h-7 px-2.5 text-xs", "bg-foreground/15 text-foreground" if is_todo else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_topic_status(id, "todo".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Todo"
                                        )
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("h-7 px-2.5 text-xs", "bg-amber-500/20 text-amber-300" if is_prog else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_topic_status(id, "in_progress".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Doing"
                                        )
                                        button(
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            attrs: attributes! {
                                                class=(class!("h-7 px-2.5 text-xs", "bg-emerald-500/20 text-emerald-300" if is_done else "text-muted-foreground"))
                                                @click=$(async |_e: Event| {
                                                    set_topic_status(id, "done".to_owned()).await;
                                                    revision.increment();
                                                })
                                            },
                                            "Done"
                                        )
                                    </div>
                                    link(
                                        href: href!(topic_id::page, topic_id: id),
                                        attrs: attributes! { class="inline-flex h-8 items-center gap-1 rounded-md border border-border bg-background/60 px-3 text-xs font-medium text-foreground hover:border-cyan-500/40 hover:text-cyan-300 transition-colors" },
                                        "Guide"
                                        icon(data: iconify_icon!("lucide:arrow-right"), attrs: attributes! { class="size-3.5" })
                                    )
                                </div>
                            </div>
                        </div>
                    }
                </div>
            }
        </div>
    })
}

#[procedure]
pub async fn set_topic_status(cx: &Cx, id: u64, status: String) -> Result<()> {
    RoadmapTopic::set_status(cx, id, &status).await
}
