use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::page,
    runtime::{Event, Signal, procedure, shard, signal},
    view::{View, attributes, class, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button},
    card::{card, card_content, card_description, card_header, card_title},
    input::input,
};
use crate::features::drills::{CHEATSHEET, GotchaDrill};

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let active_tab = signal(cx, || "drills".to_owned());

    // Drills signals
    let selected_id = signal(cx, || 0u64);
    let last_result = signal(cx, String::new);
    let drill_rev = signal(cx, || 0u32);

    // Cheatsheet signals
    let cheat_query = signal(cx, String::new);
    let cheat_cat = signal(cx, || "All".to_owned());

    Ok(view! {
        <div class="space-y-6">
            <div class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <div class="flex items-center gap-2 mb-1.5">
                        badge(variant: BadgeVariant::Amber, "Web-Dev Trap Defense")
                        badge(variant: BadgeVariant::Cyan, "Missed Attempts Tracked in SQLite")
                    </div>
                    <h1 class="text-3xl font-bold tracking-tight">"Gotcha Drills & Web-to-RN Cheatsheet"</h1>
                    <p class="mt-1 text-sm text-muted-foreground max-w-3xl">
                        "Spot real React Native runtime bugs that trip up React/Next.js web developers, or search the instant Web-to-RN mapping reference."
                    </p>
                </div>

                <div class="inline-flex rounded-xl border border-border bg-card p-1 self-start">
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if active_tab.get() == "drills" { "bg-cyan-500/20 text-cyan-300" } else { "text-muted-foreground" })
                            @click=$(|_e: Event| active_tab.set("drills".to_owned()))
                        },
                        icon(data: iconify_icon!("lucide:bug"), attrs: attributes! { class="size-4" })
                        "Spot the RN Bug"
                    )
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if active_tab.get() == "cheatsheet" { "bg-cyan-500/20 text-cyan-300" } else { "text-muted-foreground" })
                            @click=$(|_e: Event| active_tab.set("cheatsheet".to_owned()))
                        },
                        icon(data: iconify_icon!("lucide:book-open"), attrs: attributes! { class="size-4" })
                        "Web -> RN Cheatsheet"
                    )
                </div>
            </div>

            // Tab 1: Gotcha Drills
            <div :class=$(if active_tab.get() == "drills" { "block" } else { "hidden" })>
                drills_board(
                    selected_id: selected_id,
                    last_result: last_result,
                    revision: drill_rev
                )
            </div>

            // Tab 2: Searchable Cheatsheet
            <div :class=$(if active_tab.get() == "cheatsheet" { "block space-y-5" } else { "hidden" })>
                card(
                    card_content(
                        <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                            <div class="flex flex-wrap items-center gap-1.5">
                                for cat in ["All", "Core UI", "Styling", "Navigation", "Storage & Data", "Native APIs", "Build & Release"] {
                                    let cat_owned = cat.to_owned();
                                    button(
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! {
                                            class="h-7 px-2.5 text-xs"
                                            :class=$(if cheat_cat.get() == cat_owned { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                            @click=$(|_e: Event| cheat_cat.set(cat_owned.clone()))
                                        },
                                        (cat)
                                    )
                                }
                            </div>
                            <div class="w-full lg:w-72">
                                input(attrs: attributes! {
                                    type="search"
                                    placeholder="Search div, onClick, localStorage, 100vh..."
                                    :value=$(cheat_query.get())
                                    @input=$(|e: Event| cheat_query.set(e.target.value))
                                })
                            </div>
                        </div>
                    )
                )

                cheatsheet_results(
                    query: $(cheat_query.get()),
                    category: $(cheat_cat.get())
                )
            </div>
        </div>
    })
}

#[shard]
pub async fn drills_board(
    cx: &Cx,
    selected_id: Signal<u64>,
    last_result: Signal<String>,
    revision: Signal<u32>,
) -> Result<impl View> {
    let _ = revision.get();
    let active_id = selected_id.get();
    let feedback = last_result.get();
    let drills = GotchaDrill::list_all(cx).await?;
    let stats = GotchaDrill::stats(&drills);

    let current_idx = drills
        .iter()
        .position(|d| d.id == active_id)
        .or_else(|| drills.iter().position(|d| !d.solved))
        .unwrap_or(0);
    let current = drills.get(current_idx).cloned();
    let current_id = current.as_ref().map(|c| c.id).unwrap_or(0);
    let next_id = drills
        .get((current_idx + 1) % drills.len().max(1))
        .map(|d| d.id)
        .unwrap_or(0);

    let accuracy = if stats.total_attempts == 0 {
        100
    } else {
        ((stats.total_attempts.saturating_sub(stats.total_missed)) * 100) / stats.total_attempts
    };

    Ok(view! {
        <div class="space-y-5">
            // Stats Strip
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-border bg-card px-5 py-3.5">
                <div class="flex flex-wrap items-center gap-4 text-xs">
                    <span class="font-semibold text-foreground">
                        "Solved: " <span class="text-emerald-300">(stats.solved) "/" (stats.total)</span>
                    </span>
                    <span class="text-muted-foreground">
                        "Attempts: " <strong class="text-foreground">(stats.total_attempts)</strong>
                    </span>
                    <span class="text-muted-foreground">
                        "Missed: " <strong class="text-rose-300">(stats.total_missed)</strong>
                    </span>
                    <span class="text-muted-foreground">
                        "Accuracy: " <strong class="text-cyan-300">(accuracy) "%"</strong>
                    </span>
                </div>
                button(
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    attrs: attributes! {
                        @click=$(async |_e: Event| {
                            reset_drills_progress().await;
                            last_result.set("".to_owned());
                            revision.increment();
                        })
                    },
                    icon(data: iconify_icon!("lucide:rotate-ccw"), attrs: attributes! { class="size-3.5" })
                    "Reset Stats"
                )
            </div>

            <div class="grid gap-6 lg:grid-cols-12 items-start">
                // Drill Selector Sidebar
                <div class="lg:col-span-4 space-y-2">
                    for d in &drills {
                        let did = d.id;
                        let is_selected = current_id == did;
                        <button
                            type="button"
                            class=(class!(
                                "w-full text-left rounded-xl border p-3 transition-colors cursor-pointer",
                                "border-cyan-500/50 bg-cyan-950/20" if is_selected else "border-border bg-card hover:border-cyan-500/30"
                            ))
                            @click=$(|_e: Event| {
                                selected_id.set(did);
                                last_result.set("".to_owned());
                            })
                        >
                            <div class="flex items-center justify-between gap-2">
                                <span class="text-[11px] font-medium text-muted-foreground">
                                    "#" (d.sort_order) " · " (&d.category)
                                </span>
                                <div class="flex items-center gap-1.5">
                                    if d.missed > 0 {
                                        badge(variant: BadgeVariant::Rose, (d.missed) " miss")
                                    }
                                    if d.solved {
                                        badge(variant: BadgeVariant::Emerald, "Solved")
                                    }
                                </div>
                            </div>
                            <p class="mt-1 text-xs font-semibold text-foreground">(&d.title)</p>
                        </button>
                    }
                </div>

                // Active Drill Stage
                <div class="lg:col-span-8">
                    if let Some(drill) = current {
                        let did = drill.id;
                        let show_solution = drill.solved || feedback == "correct";

                        card(
                            card_header(
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <div class="flex items-center gap-2">
                                        badge(variant: BadgeVariant::Amber, (&drill.category))
                                        if drill.solved {
                                            badge(variant: BadgeVariant::Emerald, "Solved ✓")
                                        }
                                    </div>
                                    <span class="text-xs text-muted-foreground">
                                        "Attempts: " (drill.attempts) " · Missed: " (drill.missed)
                                    </span>
                                </div>
                                card_title(attrs: attributes! { class="mt-2 text-xl" }, (&drill.title))
                                card_description("Spot what breaks or misbehaves in React Native below:")
                            )
                            card_content(
                                <div class="space-y-5">
                                    <pre class="overflow-x-auto rounded-xl border border-rose-500/25 bg-zinc-950 p-4 text-xs leading-relaxed text-zinc-100">
                                        <code>(&drill.buggy_code)</code>
                                    </pre>

                                    if feedback == "wrong" {
                                        <div class="rounded-lg border border-rose-500/40 bg-rose-950/30 px-4 py-2.5 text-xs text-rose-200">
                                            "Not quite — missed attempt logged in SQLite. Re-read the snippet through a React Native lens and try again!"
                                        </div>
                                    } else if feedback == "correct" {
                                        <div class="rounded-lg border border-emerald-500/40 bg-emerald-950/30 px-4 py-2.5 text-xs text-emerald-200">
                                            "Spot on! Bug identified and marked solved in SQLite."
                                        </div>
                                    }

                                    // 4 Answer Options
                                    <div class="space-y-2.5">
                                        for (letter, text) in [
                                            ("A", drill.option_a.as_str()),
                                            ("B", drill.option_b.as_str()),
                                            ("C", drill.option_c.as_str()),
                                            ("D", drill.option_d.as_str()),
                                        ] {
                                            let choice = letter.to_owned();
                                            let is_correct_opt = show_solution && drill.correct_option == letter;
                                            <button
                                                type="button"
                                                class=(class!(
                                                    "w-full text-left flex items-start gap-3 rounded-xl border p-3.5 text-sm transition-colors cursor-pointer",
                                                    "border-emerald-500/50 bg-emerald-950/25 text-emerald-100" if is_correct_opt else "border-border bg-background/60 hover:border-cyan-500/40 text-foreground"
                                                ))
                                                @click=$(async |_e: Event| {
                                                    let ok = submit_drill_choice(did, choice.clone()).await;
                                                    if ok {
                                                        last_result.set("correct".to_owned());
                                                    } else {
                                                        last_result.set("wrong".to_owned());
                                                    }
                                                    revision.increment();
                                                })
                                            >
                                                <span class="flex size-6 shrink-0 items-center justify-center rounded-md border border-border bg-card text-xs font-bold">
                                                    (letter)
                                                </span>
                                                <span class="text-xs sm:text-sm leading-relaxed">(text)</span>
                                            </button>
                                        }
                                    </div>

                                    // Explanation & Fixed RN Code once solved
                                    if show_solution {
                                        <div class="space-y-3 rounded-xl border border-emerald-500/30 bg-emerald-950/15 p-4">
                                            <div class="flex items-center justify-between gap-2">
                                                <div class="flex items-center gap-2 text-sm font-semibold text-emerald-300">
                                                    icon(data: iconify_icon!("lucide:check-circle-2"), attrs: attributes! { class="size-4" })
                                                    "Why & How to Fix It"
                                                </div>
                                                button(
                                                    variant: ButtonVariant::Primary,
                                                    size: ButtonSize::Sm,
                                                    attrs: attributes! {
                                                        @click=$(|_e: Event| {
                                                            selected_id.set(next_id);
                                                            last_result.set("".to_owned());
                                                        })
                                                    },
                                                    "Next Drill ->"
                                                )
                                            </div>
                                            <p class="text-xs sm:text-sm leading-relaxed text-foreground/90">
                                                (&drill.explanation)
                                            </p>
                                            <pre class="overflow-x-auto rounded-lg border border-emerald-500/20 bg-zinc-950 p-3.5 text-xs leading-relaxed text-emerald-200">
                                                <code>(&drill.fixed_code)</code>
                                            </pre>
                                        </div>
                                    }
                                </div>
                            )
                        )
                    }
                </div>
            </div>
        </div>
    })
}

#[shard]
pub async fn cheatsheet_results(cx: &Cx, query: String, category: String) -> Result<impl View> {
    let q = query.trim().to_lowercase();
    let matches: Vec<_> = CHEATSHEET
        .iter()
        .filter(|e| category == "All" || e.category == category)
        .filter(|e| {
            q.is_empty()
                || e.web.to_lowercase().contains(&q)
                || e.rn.to_lowercase().contains(&q)
                || e.note.to_lowercase().contains(&q)
                || e.category.to_lowercase().contains(&q)
        })
        .collect();

    Ok(view! {
        <div class="space-y-3">
            <p class="text-xs text-muted-foreground">
                "Showing " (matches.len()) " of " (CHEATSHEET.len()) " Web -> React Native mappings"
            </p>
            if matches.is_empty() {
                <div class="rounded-xl border border-dashed border-border p-10 text-center text-sm text-muted-foreground">
                    "No cheatsheet entries matched your query."
                </div>
            } else {
                <div class="grid gap-3 md:grid-cols-2">
                    for entry in matches {
                        <div class="rounded-xl border border-border bg-card p-4 space-y-2.5">
                            <div class="flex items-center justify-between gap-2">
                                badge(variant: BadgeVariant::Neutral, (entry.category))
                            </div>
                            <div class="grid gap-2 sm:grid-cols-2">
                                <div class="rounded-lg border border-border/70 bg-background/60 p-2.5">
                                    <span class="block text-[10px] uppercase tracking-wider text-muted-foreground mb-1">"Web React / CSS"</span>
                                    <code class="text-xs text-zinc-200">(entry.web)</code>
                                </div>
                                <div class="rounded-lg border border-cyan-500/25 bg-cyan-950/20 p-2.5">
                                    <span class="block text-[10px] uppercase tracking-wider text-cyan-300 mb-1">"React Native / Expo"</span>
                                    <code class="text-xs text-cyan-100">(entry.rn)</code>
                                </div>
                            </div>
                            <p class="text-xs text-muted-foreground leading-relaxed">(entry.note)</p>
                        </div>
                    }
                </div>
            }
        </div>
    })
}

#[procedure]
pub async fn submit_drill_choice(cx: &Cx, id: u64, choice: String) -> Result<bool> {
    GotchaDrill::submit_answer(cx, id, &choice).await
}

#[procedure]
pub async fn reset_drills_progress(cx: &Cx) -> Result<()> {
    GotchaDrill::reset_all(cx).await
}
