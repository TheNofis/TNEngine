use crate::samples::hex;
use tnengine::{
    components::button::Button,
    gpui::{ClipboardItem, Div, FontWeight, Pixels, relative},
    prelude::*,
};

pub(super) fn theme(width: Pixels, cx: &App) -> Div {
    let t = tokens(cx);
    let color = hex(t.colors.accent);
    let copy = ui::button("accent-hex", color.clone(), cx)
        .ghost()
        .icon(IconName::Copy)
        .text_color(t.colors.muted)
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
        .children(
            [
                (Palette::Graphite, "Graphite"),
                (Palette::Slate, "Slate"),
                (Palette::Midnight, "Midnight"),
                (Palette::Warm, "Warm"),
            ]
            .map(|(palette, name)| palette_option(palette, name, cx)),
        );
    ui::column(cx)
        .pt_1()
        .gap(t.gap + px(4.))
        .child(
            ui::row(cx)
                .justify_between()
                .child(ui::heading(tr(cx, "gallery-theme"), cx))
                .child(copy),
        )
        .child(palettes)
        .child(settings::accent_picker(cx))
}

fn palette_option(palette: Palette, name: &'static str, cx: &App) -> Button {
    let t = tokens(cx);
    let current = preferences(cx).theme;
    let selected = current.palette == palette;
    let colors = ui::Colors::resolve(current.palette(palette), t.dark);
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
        .h_full()
        .bg(colors.sidebar)
        .gap(px(5.))
        .p_2()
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
        .px(px(10.))
        .child(line(0.6).bg(colors.text.opacity(0.75)))
        .child(line(0.85))
        .child(
            div()
                .rounded(px(3.))
                .w(relative(0.35))
                .h(px(8.))
                .bg(colors.accent),
        );
    let miniature = div()
        .w_full()
        .flex()
        .bg(colors.background)
        .h(px(54.))
        .flex_shrink_0()
        .child(nav)
        .child(content);
    let fg = if selected {
        t.colors.accent
    } else {
        t.colors.text
    };
    let caption = ui::row(cx)
        .h(t.control)
        .px(px(10.))
        .bg(if selected {
            t.colors.selected
        } else {
            t.colors.surface
        })
        .justify_between()
        .text_size(t.caption)
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(div().min_w_0().truncate().child(name))
        .when(selected, |s| {
            s.child(Icon::new(IconName::Check).size(t.body))
        });
    Button::new(("palette-tile", palette as usize))
        .ghost()
        .tab_stop(true)
        .selected(selected)
        .aria_selected(selected)
        .accessibility_label(name)
        .w_full()
        .min_w_0()
        .h(px(58.) + t.control)
        .p_0()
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
                .child(miniature)
                .child(caption),
        )
        .on_click(move |_, w, cx| update_preferences(w, cx, |p| p.theme.palette = palette))
}
