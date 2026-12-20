//! Выбор оформления в конструкторе и на панели инструментов.
use crate::samples::hex;
use tnengine::{
    components::{ActiveTheme, button::Button, popover::Popover},
    gpui::{Anchor, ClipboardItem, Div, FontWeight, Pixels, relative},
    prelude::*,
};

const PALETTES: [Palette; 4] = [
    Palette::Graphite,
    Palette::Slate,
    Palette::Midnight,
    Palette::Warm,
];

fn name(palette: Palette) -> &'static str {
    match palette {
        Palette::Graphite => "Graphite",
        Palette::Slate => "Slate",
        Palette::Midnight => "Midnight",
        Palette::Warm => "Warm",
    }
}

pub(super) fn picker(wide: bool, cx: &App) -> Popover {
    let t = tokens(cx);
    let label = tr(cx, "gallery-quick-theme");
    let current = name(preferences(cx).theme.palette);
    let trigger = if wide {
        Button::new("accent-menu")
            .ghost()
            .h(t.control)
            .accessibility_label(format!("{label} · {current}"))
            .tooltip(label)
            .child(
                ui::row(cx)
                    .child(
                        Icon::new(IconName::Palette)
                            .size(t.body + px(3.))
                            .text_color(t.colors.accent),
                    )
                    .child(current)
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(t.body)
                            .text_color(t.colors.muted),
                    ),
            )
    } else {
        ui::icon_button("accent-menu", IconName::Palette, label, cx).text_color(t.colors.accent)
    };
    Popover::new("pick-accent")
        .anchor(Anchor::TopRight)
        .trigger(trigger)
        .content(|_, w, cx| {
            let t = tokens(cx);
            let width = (t.control * 6. + t.gap * 5.).max(px(266.));
            let options = div()
                .id("quick-palettes")
                .role(tnengine::gpui::Role::Group)
                .aria_label(tr(cx, "tn-palette"))
                .grid()
                .grid_cols(2)
                .gap(t.gap)
                .children(PALETTES.map(|palette| palette_option(palette, false, cx)));
            ui::column(cx)
                .w(width)
                .gap(px(6.))
                .when(
                    w.viewport_size().height >= t.control * 4. + t.body * 3. + px(160.),
                    |s| s.child(ui::heading(tr(cx, "tn-palette"), cx)),
                )
                .child(options)
                .child(ui::divider(cx))
                .child(settings::accent_picker(cx).py_0().gap_y(px(4.)))
        })
}

pub(super) fn theme(width: Pixels, cx: &App) -> Div {
    let t = tokens(cx);
    let color = hex(t.colors.accent);
    let copy = Button::new("accent-hex")
        .h(t.control)
        .child(
            ui::row(cx)
                .child(div().rounded_full().size(t.caption).bg(t.colors.accent))
                .child(
                    div()
                        .text_size(t.caption)
                        .font_family(cx.theme().mono_font_family.clone())
                        .child(color.clone()),
                )
                .child(
                    Icon::new(IconName::Copy)
                        .size(t.body)
                        .text_color(t.colors.muted),
                ),
        )
        .accessibility_label(format!("{} {color}", tr(cx, "gallery-copy-accent")))
        .tooltip(tr(cx, "gallery-copy-accent"))
        .on_click(move |_, w, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(color.clone()));
            ui::notify(format!("{} · {color}", tr(cx, "gallery-copied")), w, cx);
        });
    let count = if width >= (t.body * 9. + t.gap) * 4. {
        4
    } else {
        2
    };
    let palettes = div()
        .grid()
        .grid_cols(count)
        .gap(t.gap + px(4.))
        .w_full()
        .children(PALETTES.map(|palette| palette_option(palette, true, cx)));
    let accents = settings::accent_picker(cx).min_w_0().py_0();
    let accent_row = if width < t.control * 6. + t.gap * 5. + t.body * 10. {
        ui::column(cx).child(accents).child(copy.w_full())
    } else {
        ui::row(cx)
            .gap(t.padding)
            .child(accents.flex_1())
            .child(copy)
    };
    ui::column(cx)
        .pt_1()
        .gap(t.gap + px(4.))
        .child(ui::heading(tr(cx, "gallery-theme"), cx))
        .child(palettes)
        .child(accent_row.pt(t.gap))
}

fn miniature(colors: ui::Colors) -> Div {
    let line = |fraction| {
        div()
            .rounded_full()
            .h(px(4.))
            .w(relative(fraction))
            .bg(colors.muted.opacity(0.52))
    };
    let nav = div()
        .flex()
        .flex_col()
        .w(relative(0.26))
        .justify_center()
        .h_full()
        .bg(colors.sidebar)
        .gap(px(6.))
        .px(px(8.))
        .child(line(0.8).bg(colors.accent))
        .child(line(0.95))
        .child(line(0.6));
    let content = div()
        .flex()
        .flex_col()
        .justify_center()
        .flex_1()
        .min_w_0()
        .gap(px(6.))
        .px(px(12.))
        .child(line(0.55).bg(colors.text.opacity(0.85)))
        .child(line(0.82))
        .child(
            div()
                .flex()
                .gap(px(5.))
                .child(line(0.32).h(px(9.)).bg(colors.accent))
                .child(line(0.23).h(px(9.)).bg(colors.border)),
        );
    div()
        .w_full()
        .flex()
        .bg(colors.background)
        .h(px(58.))
        .flex_shrink_0()
        .child(nav)
        .child(content)
}

fn palette_option(palette: Palette, preview: bool, cx: &App) -> Button {
    let t = tokens(cx);
    let current = preferences(cx).theme;
    let selected = current.palette == palette;
    let name = name(palette);
    let fg = if selected {
        t.colors.accent
    } else {
        t.colors.text
    };
    let caption = ui::row(cx)
        .h(t.control)
        .px(px(9.))
        .gap_1()
        .justify_between()
        .text_size(t.caption)
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(fg)
        .child(div().min_w_0().truncate().child(name))
        .when(selected, |s| {
            s.child(Icon::new(IconName::CircleCheck).size(t.body))
        });
    Button::new(("palette-tile", palette as usize))
        .ghost()
        .tab_stop(true)
        .selected(selected)
        .aria_selected(selected)
        .accessibility_label(name)
        .w_full()
        .min_w_0()
        .h(if preview { px(62.) } else { px(4.) } + t.control)
        .p_0()
        .bg(if selected {
            t.colors.selected
        } else {
            t.colors.surface
        })
        .border_2()
        .border_color(if selected {
            t.colors.accent
        } else {
            t.colors.border
        })
        .rounded(t.panel_radius)
        .child(
            ui::column(cx)
                .w_full()
                .gap_0()
                .rounded(t.panel_radius - px(2.))
                .overflow_hidden()
                .when(preview, |s| {
                    s.child(miniature(ui::Colors::resolve(
                        current.palette(palette),
                        t.dark,
                    )))
                })
                .child(caption),
        )
        .on_click(move |_, w, cx| update_preferences(w, cx, |p| p.theme.palette = palette))
}
