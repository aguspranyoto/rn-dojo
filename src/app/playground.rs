use topcoat::{
    Result,
    context::Cx,
    icon::{icon, iconify::iconify_icon},
    router::page,
    runtime::{Event, Signal, procedure, shard, signal},
    view::{View, attributes, view},
};

use crate::components::{
    badge::{BadgeVariant, badge},
    button::{ButtonSize, ButtonVariant, button},
    card::{card, card_content, card_description, card_header, card_title},
    input::input,
};
use crate::features::playground::FlexPreset;

fn box_inline_style(visible: bool, flex_one: bool) -> String {
    format!(
        "display: {}; flex: {};",
        if visible { "flex" } else { "none" },
        if flex_one { "1 1 0%" } else { "0 0 auto" }
    )
}

fn render_code_preview_rust(
    mode: &str,
    dir: &str,
    jc: &str,
    ai: &str,
    gap: u32,
    pad: u32,
    safe: bool,
    count: u32,
    flex_one: bool,
) -> String {
    let wrapper = if safe { "SafeAreaView" } else { "View" };
    let import_safe = if safe {
        "import { SafeAreaView } from 'react-native-safe-area-context';\n"
    } else {
        ""
    };

    if mode == "nativewind" {
        let dir_cls = match dir {
            "row" => "flex-row",
            "column-reverse" => "flex-col-reverse",
            "row-reverse" => "flex-row-reverse",
            _ => "flex-col",
        };
        let jc_cls = match jc {
            "center" => "justify-center",
            "flex-end" => "justify-end",
            "space-between" => "justify-between",
            "space-around" => "justify-around",
            "space-evenly" => "justify-evenly",
            _ => "justify-start",
        };
        let ai_cls = match ai {
            "flex-start" => "items-start",
            "center" => "items-center",
            "flex-end" => "items-end",
            _ => "items-stretch",
        };
        let gap_cls = match gap {
            0 => "gap-0",
            4 => "gap-1",
            8 => "gap-2",
            12 => "gap-3",
            16 => "gap-4",
            _ => "gap-6",
        };
        let pad_cls = match pad {
            0 => "p-0",
            8 => "p-2",
            12 => "p-3",
            16 => "p-4",
            _ => "p-6",
        };
        let item_flex = if flex_one { " flex-1" } else { "" };
        format!(
            "{import_safe}import {{ View, Text }} from 'react-native';\n\nexport function DemoScreen() {{\n  return (\n    <{wrapper} className=\"flex-1 {dir_cls} {jc_cls} {ai_cls} {gap_cls} {pad_cls} bg-zinc-950\">\n      {{/* {count} child items */}}\n      <View className=\"rounded-xl bg-cyan-500/20 border border-cyan-400/40 p-3{item_flex}\">\n        <Text className=\"text-cyan-200 font-semibold\">Box 1</Text>\n      </View>\n    </{wrapper}>\n  );\n}}"
        )
    } else {
        let item_flex = if flex_one { "\n    flex: 1," } else { "" };
        format!(
            "{import_safe}import {{ StyleSheet, View, Text }} from 'react-native';\n\nexport function DemoScreen() {{\n  return (\n    <{wrapper} style={{styles.container}}>\n      {{/* {count} child items */}}\n      <View style={{styles.box}}>\n        <Text style={{styles.label}}>Box 1</Text>\n      </View>\n    </{wrapper}>\n  );\n}}\n\nconst styles = StyleSheet.create({{\n  container: {{\n    flex: 1,\n    flexDirection: '{dir}',\n    justifyContent: '{jc}',\n    alignItems: '{ai}',\n    gap: {gap},\n    padding: {pad},\n  }},\n  box: {{{item_flex}\n    padding: 12,\n    borderRadius: 12,\n  }},\n  label: {{ color: '#a5f3fc', fontWeight: '600' }},\n}});"
        )
    }
}

#[page]
pub async fn page(cx: &Cx) -> Result<impl View> {
    let flex_dir = signal(cx, || "column".to_owned());
    let justify = signal(cx, || "flex-start".to_owned());
    let align = signal(cx, || "stretch".to_owned());
    let gap = signal(cx, || 12u32);
    let padding = signal(cx, || 16u32);
    let safe_area = signal(cx, || true);
    let item_count = signal(cx, || 3u32);
    let item_flex_one = signal(cx, || false);
    let code_mode = signal(cx, || "nativewind".to_owned());

    let preset_name = signal(cx, String::new);
    let preset_rev = signal(cx, || 0u32);

    Ok(view! {
        <div class="space-y-6">
            <div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <div class="flex items-center gap-2 mb-1.5">
                        badge(variant: BadgeVariant::Cyan, "Interactive Yoga / Flexbox Lab")
                        badge(variant: BadgeVariant::Amber, "RN Default: flexDirection = 'column'")
                    </div>
                    <h1 class="text-3xl font-bold tracking-tight">"Mobile Flexbox Playground"</h1>
                    <p class="mt-1 text-sm text-muted-foreground max-w-3xl">
                        "Test React Native layout props inside a live reactive phone frame, toggle SafeAreaView insets, copy NativeWind or StyleSheet code, and save presets to SQLite."
                    </p>
                </div>
            </div>

            <div class="grid gap-6 xl:grid-cols-12 items-start">
                // LEFT: Controls Panel
                <div class="xl:col-span-4 space-y-5">
                    card(
                        card_header(
                            <div class="flex items-center gap-2">
                                icon(data: iconify_icon!("lucide:sliders-horizontal"), attrs: attributes! { class="size-4 text-cyan-400" })
                                card_title("Layout Props")
                            </div>
                            card_description("Updates the phone frame instantly in the browser.")
                        )
                        card_content(
                            <div class="space-y-4 text-xs">
                                // flexDirection
                                <div>
                                    <label class="mb-1.5 block font-semibold text-foreground">"flexDirection"</label>
                                    <div class="grid grid-cols-2 gap-1.5">
                                        for opt in ["column", "row", "column-reverse", "row-reverse"] {
                                            let opt_owned = opt.to_owned();
                                            button(
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                attrs: attributes! {
                                                    class="text-xs font-mono"
                                                    :class=$(if flex_dir.get() == opt_owned { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                    @click=$(|_e: Event| flex_dir.set(opt_owned.clone()))
                                                },
                                                (opt)
                                            )
                                        }
                                    </div>
                                </div>

                                // justifyContent
                                <div>
                                    <label class="mb-1.5 block font-semibold text-foreground">"justifyContent (Main Axis)"</label>
                                    <div class="grid grid-cols-2 gap-1.5">
                                        for opt in ["flex-start", "center", "flex-end", "space-between", "space-around", "space-evenly"] {
                                            let opt_owned = opt.to_owned();
                                            button(
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                attrs: attributes! {
                                                    class="text-xs font-mono"
                                                    :class=$(if justify.get() == opt_owned { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                    @click=$(|_e: Event| justify.set(opt_owned.clone()))
                                                },
                                                (opt)
                                            )
                                        }
                                    </div>
                                </div>

                                // alignItems
                                <div>
                                    <label class="mb-1.5 block font-semibold text-foreground">"alignItems (Cross Axis)"</label>
                                    <div class="grid grid-cols-2 gap-1.5">
                                        for opt in ["stretch", "flex-start", "center", "flex-end"] {
                                            let opt_owned = opt.to_owned();
                                            button(
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                attrs: attributes! {
                                                    class="text-xs font-mono"
                                                    :class=$(if align.get() == opt_owned { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                    @click=$(|_e: Event| align.set(opt_owned.clone()))
                                                },
                                                (opt)
                                            )
                                        }
                                    </div>
                                </div>

                                // Gap & Padding
                                <div class="grid grid-cols-2 gap-3">
                                    <div>
                                        <label class="mb-1.5 block font-semibold text-foreground">"gap"</label>
                                        <div class="flex flex-wrap gap-1">
                                            for val in [0u32, 4, 8, 12, 16, 24] {
                                                button(
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    attrs: attributes! {
                                                        class="h-7 px-2 text-xs font-mono"
                                                        :class=$(if gap.get() == val { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                        @click=$(|_e: Event| gap.set(val))
                                                    },
                                                    (val)
                                                )
                                            }
                                        </div>
                                    </div>
                                    <div>
                                        <label class="mb-1.5 block font-semibold text-foreground">"padding"</label>
                                        <div class="flex flex-wrap gap-1">
                                            for val in [0u32, 8, 12, 16, 24] {
                                                button(
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    attrs: attributes! {
                                                        class="h-7 px-2 text-xs font-mono"
                                                        :class=$(if padding.get() == val { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                        @click=$(|_e: Event| padding.set(val))
                                                    },
                                                    (val)
                                                )
                                            }
                                        </div>
                                    </div>
                                </div>

                                // Child Boxes & Switches
                                <div class="grid grid-cols-2 gap-3 pt-1 border-t border-border">
                                    <div>
                                        <label class="mb-1.5 block font-semibold text-foreground">"Boxes: " $(item_count.get())</label>
                                        <div class="flex gap-1">
                                            for cnt in 2u32..=6u32 {
                                                button(
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    attrs: attributes! {
                                                        class="h-7 w-7 px-0 text-xs font-mono"
                                                        :class=$(if item_count.get() == cnt { "border-cyan-500/60 bg-cyan-500/15 text-cyan-300" } else { "" })
                                                        @click=$(|_e: Event| item_count.set(cnt))
                                                    },
                                                    (cnt)
                                                )
                                            }
                                        </div>
                                    </div>
                                    <div class="space-y-1.5">
                                        <label class="block font-semibold text-foreground">"Mobile Modifiers"</label>
                                        <div class="flex flex-wrap gap-1.5">
                                            button(
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                attrs: attributes! {
                                                    class="h-7 px-2.5 text-xs"
                                                    :class=$(if safe_area.get() { "border-emerald-500/60 bg-emerald-500/15 text-emerald-300" } else { "" })
                                                    @click=$(|_e: Event| safe_area.toggle())
                                                },
                                                $(if safe_area.get() { "SafeArea: ON" } else { "SafeArea: OFF" })
                                            )
                                            button(
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                attrs: attributes! {
                                                    class="h-7 px-2.5 text-xs font-mono"
                                                    :class=$(if item_flex_one.get() { "border-violet-500/60 bg-violet-500/15 text-violet-300" } else { "" })
                                                    @click=$(|_e: Event| item_flex_one.toggle())
                                                },
                                                $(if item_flex_one.get() { "flex: 1 ON" } else { "flex: 1 OFF" })
                                            )
                                        </div>
                                    </div>
                                </div>
                            </div>
                        )
                    )

                    // Save Preset Form
                    card(
                        card_header(
                            card_title("Save Current Layout Preset")
                            card_description("Persists to SQLite so you can recall layouts anytime.")
                        )
                        card_content(
                            <form
                                class="flex gap-2"
                                @submit=$(async |e: Event| {
                                    e.prevent_default();
                                    save_flex_preset(
                                        preset_name.get(),
                                        flex_dir.get(),
                                        justify.get(),
                                        align.get(),
                                        gap.get(),
                                        padding.get(),
                                        safe_area.get(),
                                        item_count.get(),
                                        item_flex_one.get(),
                                    ).await;
                                    preset_name.set("".to_owned());
                                    preset_rev.increment();
                                })
                            >
                                input(attrs: attributes! {
                                    type="text"
                                    placeholder="Preset name (e.g. Profile Header)"
                                    required=""
                                    :value=$(preset_name.get())
                                    @input=$(|e: Event| preset_name.set(e.target.value))
                                })
                                button(
                                    variant: ButtonVariant::Primary,
                                    attrs: attributes! { type="submit" },
                                    "Save"
                                )
                            </form>
                        )
                    )
                </div>

                // CENTER: Reactive Phone Frame
                <div class="xl:col-span-4 flex flex-col items-center">
                    <div class="relative w-[312px] h-[590px] rounded-[44px] border-[6px] border-zinc-700 bg-zinc-950 shadow-2xl overflow-hidden flex flex-col">
                        // Top Notch / Dynamic Island (absolute so turning SafeArea OFF visually shows overlap!)
                        <div class="pointer-events-none absolute inset-x-0 top-0 z-20 flex h-10 items-center justify-between px-6 text-[11px] font-semibold text-zinc-200">
                            <span>"9:41"</span>
                            <div class="h-5 w-24 rounded-full bg-black border border-zinc-800"></div>
                            <span class="text-[10px] text-zinc-400">"5G 98%"</span>
                        </div>

                        // SafeArea Top Inset Spacer
                        <div
                            class="shrink-0 border-b border-dashed border-emerald-500/40 bg-emerald-500/10 flex items-end justify-center pb-1 text-[10px] font-mono text-emerald-300"
                            :style=$({
                                let sa = safe_area.get();
                                raw!(
                                    "(${sa} ? 'height: 44px; display: flex;' : 'height: 0px; display: none;')",
                                    if sa { "height: 44px; display: flex;" } else { "height: 0px; display: none;" }
                                )
                            })
                        >
                            "SafeArea top inset"
                        </div>

                        // Live Flexbox Stage
                        <div
                            class="flex-1 min-h-0 overflow-hidden bg-zinc-900/60"
                            :style=$({
                                let d = flex_dir.get();
                                let jc = justify.get();
                                let ai = align.get();
                                let g = gap.get();
                                let p = padding.get();
                                raw!(
                                    "'display: flex; flex-direction: ' + ${d} + '; justify-content: ' + ${jc} + '; align-items: ' + ${ai} + '; gap: ' + ${g} + 'px; padding: ' + ${p} + 'px;'",
                                    format!("display: flex; flex-direction: {d}; justify-content: {jc}; align-items: {ai}; gap: {g}px; padding: {p}px;")
                                )
                            })
                        >
                            for idx in 1u32..=6u32 {
                                let box_color = match idx {
                                    1 => "border-cyan-400/50 bg-cyan-500/20 text-cyan-200",
                                    2 => "border-emerald-400/50 bg-emerald-500/20 text-emerald-200",
                                    3 => "border-violet-400/50 bg-violet-500/20 text-violet-200",
                                    4 => "border-amber-400/50 bg-amber-500/20 text-amber-200",
                                    5 => "border-rose-400/50 bg-rose-500/20 text-rose-200",
                                    _ => "border-sky-400/50 bg-sky-500/20 text-sky-200",
                                };
                                <div
                                    class=(format!("rounded-xl border px-3 py-2.5 text-xs font-semibold flex flex-col items-center justify-center min-w-[54px] min-h-[46px] {box_color}"))
                                    :style=$({
                                        let cnt = item_count.get();
                                        let f1 = item_flex_one.get();
                                        let visible = idx <= cnt;
                                        raw!(
                                            "'display: ' + (${visible} ? 'flex' : 'none') + '; flex: ' + (${f1} ? '1 1 0%' : '0 0 auto') + ';'",
                                            box_inline_style(visible, f1)
                                        )
                                    })
                                >
                                    <span>"Box " (idx)</span>
                                    <span class="text-[10px] opacity-75 font-mono">
                                        $(if item_flex_one.get() { "flex: 1" } else { "auto" })
                                    </span>
                                </div>
                            }
                        </div>

                        // SafeArea Bottom Inset Spacer
                        <div
                            class="shrink-0 border-t border-dashed border-emerald-500/40 bg-emerald-500/10 flex items-center justify-center text-[10px] font-mono text-emerald-300"
                            :style=$({
                                let sa = safe_area.get();
                                raw!(
                                    "(${sa} ? 'height: 28px; display: flex;' : 'height: 0px; display: none;')",
                                    if sa { "height: 28px; display: flex;" } else { "height: 0px; display: none;" }
                                )
                            })
                        >
                            "Home indicator inset"
                        </div>

                        // Home Indicator Bar
                        <div class="pointer-events-none absolute bottom-1.5 left-1/2 -translate-x-1/2 h-1 w-28 rounded-full bg-zinc-400/70"></div>
                    </div>
                    <p class="mt-3 text-center text-xs text-muted-foreground max-w-xs">
                        "Toggle " <strong class="text-foreground">"SafeArea: OFF"</strong> " to see how content collides with the iOS Dynamic Island and bottom home indicator."
                    </p>
                </div>

                // RIGHT: Live Code Preview + Saved Presets
                <div class="xl:col-span-4 space-y-5">
                    card(
                        card_header(
                            <div class="flex items-center justify-between gap-2">
                                card_title("Live RN Code")
                                <div class="inline-flex rounded-lg border border-border bg-background/60 p-0.5">
                                    button(
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! {
                                            class="h-7 px-2.5 text-xs"
                                            :class=$(if code_mode.get() == "nativewind" { "bg-cyan-500/20 text-cyan-300" } else { "text-muted-foreground" })
                                            @click=$(|_e: Event| code_mode.set("nativewind".to_owned()))
                                        },
                                        "NativeWind"
                                    )
                                    button(
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        attrs: attributes! {
                                            class="h-7 px-2.5 text-xs"
                                            :class=$(if code_mode.get() == "stylesheet" { "bg-cyan-500/20 text-cyan-300" } else { "text-muted-foreground" })
                                            @click=$(|_e: Event| code_mode.set("stylesheet".to_owned()))
                                        },
                                        "StyleSheet"
                                    )
                                </div>
                            </div>
                        )
                        card_content(
                            <pre class="overflow-x-auto rounded-lg border border-cyan-500/20 bg-zinc-950 p-3.5 text-[11px] leading-relaxed text-cyan-100">
                                <code>
                                    $({
                                        let mode = code_mode.get();
                                        let d = flex_dir.get();
                                        let jc = justify.get();
                                        let ai = align.get();
                                        let g = gap.get();
                                        let p = padding.get();
                                        let sa = safe_area.get();
                                        let cnt = item_count.get();
                                        let f1 = item_flex_one.get();
                                        raw!(
                                            r#"((mode, d, jc, ai, g, p, sa, cnt, f1) => {
  const wrapper = sa ? 'SafeAreaView' : 'View';
  const importSafe = sa ? "import { SafeAreaView } from 'react-native-safe-area-context';\n" : '';
  if (mode === 'nativewind') {
    const dirMap = { column: 'flex-col', row: 'flex-row', 'column-reverse': 'flex-col-reverse', 'row-reverse': 'flex-row-reverse' };
    const jcMap = { 'flex-start': 'justify-start', center: 'justify-center', 'flex-end': 'justify-end', 'space-between': 'justify-between', 'space-around': 'justify-around', 'space-evenly': 'justify-evenly' };
    const aiMap = { stretch: 'items-stretch', 'flex-start': 'items-start', center: 'items-center', 'flex-end': 'items-end' };
    const spMap = { 0: '0', 4: '1', 8: '2', 12: '3', 16: '4', 24: '6' };
    const gapCls = 'gap-' + (spMap[Number(g)] || '3');
    const padCls = 'p-' + (spMap[Number(p)] || '4');
    const itemFlex = f1 ? ' flex-1' : '';
    return importSafe + "import { View, Text } from 'react-native';\n\nexport function DemoScreen() {\n  return (\n    <" + wrapper + ' className="flex-1 ' + (dirMap[d] || 'flex-col') + ' ' + (jcMap[jc] || 'justify-start') + ' ' + (aiMap[ai] || 'items-stretch') + ' ' + gapCls + ' ' + padCls + ' bg-zinc-950">\n      {/* ' + cnt + ' child items */}\n      <View className="rounded-xl bg-cyan-500/20 border border-cyan-400/40 p-3' + itemFlex + '">\n        <Text className="text-cyan-200 font-semibold">Box 1</Text>\n      </View>\n    </' + wrapper + ">\n  );\n}";
  }
  const itemFlex = f1 ? '\n    flex: 1,' : '';
  return importSafe + "import { StyleSheet, View, Text } from 'react-native';\n\nexport function DemoScreen() {\n  return (\n    <" + wrapper + " style={styles.container}>\n      {/* " + cnt + " child items */}\n      <View style={styles.box}>\n        <Text style={styles.label}>Box 1</Text>\n      </View>\n    </" + wrapper + ">\n  );\n}\n\nconst styles = StyleSheet.create({\n  container: {\n    flex: 1,\n    flexDirection: '" + d + "',\n    justifyContent: '" + jc + "',\n    alignItems: '" + ai + "',\n    gap: " + g + ",\n    padding: " + p + ",\n  },\n  box: {" + itemFlex + "\n    padding: 12,\n    borderRadius: 12,\n  },\n  label: { color: '#a5f3fc', fontWeight: '600' },\n});";
})(${mode}, ${d}, ${jc}, ${ai}, ${g}, ${p}, ${sa}, ${cnt}, ${f1})"#,
                                            render_code_preview_rust(&mode, &d, &jc, &ai, g, p, sa, cnt, f1)
                                        )
                                    })
                                </code>
                            </pre>
                        )
                    )

                    saved_presets_shard(
                        flex_dir: flex_dir.clone(),
                        justify: justify.clone(),
                        align: align.clone(),
                        gap: gap.clone(),
                        padding: padding.clone(),
                        safe_area: safe_area.clone(),
                        item_count: item_count.clone(),
                        item_flex_one: item_flex_one.clone(),
                        revision: preset_rev.clone()
                    )
                </div>
            </div>
        </div>
    })
}

#[shard]
#[allow(clippy::too_many_arguments)]
pub async fn saved_presets_shard(
    cx: &Cx,
    flex_dir: Signal<String>,
    justify: Signal<String>,
    align: Signal<String>,
    gap: Signal<u32>,
    padding: Signal<u32>,
    safe_area: Signal<bool>,
    item_count: Signal<u32>,
    item_flex_one: Signal<bool>,
    revision: Signal<u32>,
) -> Result<impl View> {
    let _ = revision.get();
    let presets = FlexPreset::list_all(cx).await?;
    let preset_count = presets.len();

    Ok(view! {
        card(
            card_header(
                <div class="flex items-center justify-between">
                    card_title("Saved Presets")
                    badge(variant: BadgeVariant::Neutral, (preset_count) " saved")
                </div>
                card_description("Click any preset to load it into the phone frame.")
            )
            card_content(
                <div class="space-y-2 max-h-72 overflow-y-auto pr-1">
                    for preset in presets {
                        let id = preset.id;
                        let p_dir = preset.flex_direction.clone();
                        let p_jc = preset.justify_content.clone();
                        let p_ai = preset.align_items.clone();
                        let p_gap = preset.gap;
                        let p_pad = preset.padding;
                        let p_safe = preset.safe_area;
                        let p_cnt = preset.item_count;
                        let p_f1 = preset.item_flex_one;

                        <div class="flex items-center justify-between gap-2 rounded-lg border border-border bg-background/50 p-2.5 hover:border-cyan-500/40 transition-colors">
                            <button
                                type="button"
                                class="min-w-0 flex-1 text-left cursor-pointer"
                                @click=$(|_e: Event| {
                                    flex_dir.set(p_dir.clone());
                                    justify.set(p_jc.clone());
                                    align.set(p_ai.clone());
                                    gap.set(p_gap);
                                    padding.set(p_pad);
                                    safe_area.set(p_safe);
                                    item_count.set(p_cnt);
                                    item_flex_one.set(p_f1);
                                })
                            >
                                <p class="truncate text-xs font-semibold text-foreground">(&preset.name)</p>
                                <p class="mt-0.5 truncate text-[11px] font-mono text-muted-foreground">
                                    (&preset.flex_direction) " · " (&preset.justify_content) " · " (&preset.align_items)
                                </p>
                            </button>
                            button(
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                attrs: attributes! {
                                    class="h-7 w-7 px-0"
                                    aria-label="Delete preset"
                                    @click=$(async |_e: Event| {
                                        delete_flex_preset(id).await;
                                        revision.increment();
                                    })
                                },
                                icon(data: iconify_icon!("lucide:trash-2"), attrs: attributes! { class="size-3.5 text-muted-foreground hover:text-rose-400" })
                            )
                        </div>
                    }
                </div>
            )
        )
    })
}

#[procedure]
#[allow(clippy::too_many_arguments)]
pub async fn save_flex_preset(
    cx: &Cx,
    name: String,
    flex_direction: String,
    justify_content: String,
    align_items: String,
    gap: u32,
    padding: u32,
    safe_area: bool,
    item_count: u32,
    item_flex_one: bool,
) -> Result<()> {
    FlexPreset::save(
        cx,
        &name,
        &flex_direction,
        &justify_content,
        &align_items,
        gap,
        padding,
        safe_area,
        item_count,
        item_flex_one,
    )
    .await
}

#[procedure]
pub async fn delete_flex_preset(cx: &Cx, id: u64) -> Result<()> {
    FlexPreset::remove(cx, id).await
}
