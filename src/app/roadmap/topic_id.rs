use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::{error::bad_request, href, module_param, page},
    runtime::{Event, link, procedure, signal},
    view::{View, attributes, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button},
    card::{card, card_content, card_description, card_header, card_title},
    textarea::textarea,
};
use crate::features::roadmap::RoadmapTopic;

module_param!(pub topic_id: u64 else bad_request);

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let id = *topic_id(cx)?;
    let all_topics = RoadmapTopic::list_all(cx).await?;
    let current_idx = all_topics
        .iter()
        .position(|t| t.id == id)
        .ok_or_else(|| bad_request("Topic not found"))?;
    let topic = all_topics[current_idx].clone();
    let prev_topic = current_idx
        .checked_sub(1)
        .and_then(|i| all_topics.get(i))
        .map(|t| (t.id, t.title.clone()));
    let next_topic = all_topics
        .get(current_idx + 1)
        .map(|t| (t.id, t.title.clone()));

    let initial_status = topic.status.clone();
    let status_sig = signal(cx, move || initial_status);
    let initial_notes = topic.notes.clone();
    let notes_sig = signal(cx, move || initial_notes);
    let saved_banner = signal(cx, || false);

    let gotcha_lines: Vec<String> = topic
        .gotchas
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();

    Ok(view! {
        <div class="space-y-6">
            // Top Nav & Status Controls
            <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                link(
                    href: href!(super::page),
                    attrs: attributes! { class="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground transition-colors" },
                    icon(data: iconify_icon!("lucide:arrow-left"), attrs: attributes! { class="size-4" })
                    "Back to Roadmap"
                )
                <div class="flex items-center gap-1.5 rounded-lg border border-border bg-card p-1">
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "todo" { "bg-foreground/15 text-foreground" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("todo".to_owned());
                                update_topic_status(id, "todo".to_owned()).await;
                            })
                        },
                        "Todo"
                    )
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "in_progress" { "bg-amber-500/20 text-amber-300" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("in_progress".to_owned());
                                update_topic_status(id, "in_progress".to_owned()).await;
                            })
                        },
                        "In Progress"
                    )
                    button(
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        attrs: attributes! {
                            :class=$(if status_sig.get() == "done" { "bg-emerald-500/20 text-emerald-300" } else { "text-muted-foreground" })
                            @click=$(async |_e: Event| {
                                status_sig.set("done".to_owned());
                                update_topic_status(id, "done".to_owned()).await;
                            })
                        },
                        "Done ✓"
                    )
                </div>
            </div>

            // Title Header
            <div>
                <div class="flex flex-wrap items-center gap-2 mb-2">
                    badge(variant: BadgeVariant::Cyan, "Week " (topic.week))
                    badge(variant: BadgeVariant::Neutral, (&topic.category))
                    badge(
                        variant: BadgeVariant::Neutral,
                        icon(data: iconify_icon!("lucide:clock"), attrs: attributes! { class="size-3" })
                        (topic.est_minutes) " min"
                    )
                </div>
                <h1 class="text-2xl font-bold tracking-tight sm:text-3xl">(&topic.title)</h1>
                <p class="mt-2 text-sm text-muted-foreground max-w-3xl">(&topic.summary)</p>
            </div>

            // Side-by-Side Web React vs React Native Code Comparison
            <div class="grid gap-4 lg:grid-cols-2">
                card(
                    attrs: attributes! { class="overflow-hidden border-border" },
                    card_header(
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:globe"), attrs: attributes! { class="size-4 text-muted-foreground" })
                                card_title("Web React / Next.js / Tailwind")
                            </div>
                            badge(variant: BadgeVariant::Neutral, "What you know")
                        </div>
                    )
                    card_content(
                        <pre class="overflow-x-auto rounded-lg border border-border/80 bg-zinc-950 p-4 text-xs leading-relaxed text-zinc-200">
                            <code>(&topic.web_code)</code>
                        </pre>
                    )
                )

                card(
                    attrs: attributes! { class="overflow-hidden border-cyan-500/30" },
                    card_header(
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:smartphone"), attrs: attributes! { class="size-4 text-cyan-400" })
                                card_title("React Native / Expo / NativeWind")
                            </div>
                            badge(variant: BadgeVariant::Cyan, "Mobile Idiom")
                        </div>
                    )
                    card_content(
                        <pre class="overflow-x-auto rounded-lg border border-cyan-500/20 bg-zinc-950 p-4 text-xs leading-relaxed text-cyan-100">
                            <code>(&topic.rn_code)</code>
                        </pre>
                    )
                )
            </div>

            // Key Gotchas
            card(
                attrs: attributes! { class="border-amber-500/30 bg-amber-950/10" },
                card_header(
                    <div class="flex items-center gap-2">
                        icon(data: iconify_icon!("lucide:triangle-alert"), attrs: attributes! { class="size-5 text-amber-400" })
                        card_title("Key Web-Dev Gotchas")
                    </div>
                    card_description("Common bugs and mental-model traps when coming from React Web.")
                )
                card_content(
                    <ul class="space-y-2.5">
                        for line in gotcha_lines {
                            <li class="flex items-start gap-2.5 text-sm text-foreground/90">
                                <span class="mt-1.5 size-1.5 shrink-0 rounded-full bg-amber-400"></span>
                                <span>(line)</span>
                            </li>
                        }
                    </ul>
                )
            )

            // Editable Personal Notes
            card(
                card_header(
                    <div class="flex items-center justify-between gap-2">
                        <div class="flex items-center gap-2">
                            icon(data: iconify_icon!("lucide:notebook-pen"), attrs: attributes! { class="size-4 text-violet-400" })
                            card_title("Personal Study Notes")
                        </div>
                        <span class="text-xs font-medium text-emerald-300">
                            $(if saved_banner.get() { "Saved to SQLite ✓" } else { "" })
                        </span>
                    </div>
                    card_description("Jot down Expo CLI commands, edge cases you hit, or reminders for your portfolio builds.")
                )
                card_content(
                    <form
                        class="space-y-3"
                        @submit=$(async |e: Event| {
                            e.prevent_default();
                            save_topic_notes(id, notes_sig.get()).await;
                            saved_banner.set(true);
                        })
                    >
                        textarea(attrs: attributes! {
                            rows="5"
                            placeholder="Write your notes, snippets, or questions here..."
                            :value=$(notes_sig.get())
                            @input=$(|e: Event| {
                                notes_sig.set(e.target.value);
                                saved_banner.set(false);
                            })
                        })
                        <div class="flex justify-end">
                            button(
                                variant: ButtonVariant::Primary,
                                attrs: attributes! { type="submit" },
                                icon(data: iconify_icon!("lucide:save"), attrs: attributes! { class="size-4" })
                                "Save Notes"
                            )
                        </div>
                    </form>
                )
            )

            // Prev / Next Topic Footer
            <div class="flex flex-col gap-3 border-t border-border pt-6 sm:flex-row sm:items-center sm:justify-between">
                if let Some((prev_id, prev_title)) = prev_topic {
                    link(
                        href: href!(page, topic_id: prev_id),
                        attrs: attributes! { class="inline-flex items-center gap-2 rounded-lg border border-border bg-card px-4 py-2.5 text-xs hover:border-cyan-500/40 transition-colors" },
                        icon(data: iconify_icon!("lucide:chevron-left"), attrs: attributes! { class="size-4 text-muted-foreground" })
                        <div class="text-left">
                            <span class="block text-[10px] uppercase tracking-wider text-muted-foreground">"Previous"</span>
                            <span class="font-medium text-foreground">(prev_title)</span>
                        </div>
                    )
                } else {
                    <div></div>
                }

                if let Some((next_id, next_title)) = next_topic {
                    link(
                        href: href!(page, topic_id: next_id),
                        attrs: attributes! { class="inline-flex items-center gap-2 rounded-lg border border-border bg-card px-4 py-2.5 text-xs hover:border-cyan-500/40 transition-colors" },
                        <div class="text-right">
                            <span class="block text-[10px] uppercase tracking-wider text-muted-foreground">"Next Topic"</span>
                            <span class="font-medium text-foreground">(next_title)</span>
                        </div>
                        icon(data: iconify_icon!("lucide:chevron-right"), attrs: attributes! { class="size-4 text-muted-foreground" })
                    )
                }
            </div>
        </div>
    })
}

#[procedure]
pub async fn update_topic_status(cx: &Cx, id: u64, status: String) -> Result<()> {
    RoadmapTopic::set_status(cx, id, &status).await
}

#[procedure]
pub async fn save_topic_notes(cx: &Cx, id: u64, notes: String) -> Result<()> {
    RoadmapTopic::save_notes(cx, id, &notes).await
}
