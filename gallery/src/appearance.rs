//! Выбор оформления в конструкторе и на панели инструментов.
use super::copy::{Copies, Source};
use tnengine::{
    components::{ActiveTheme, Colorize, button::Button, popover::Popover},
    gpui::{Anchor, Div, FontWeight, Pixels, relative, transparent_black},
    prelude::*,
    ui::theme::{PALETTES, palette_name},
};

pub(super) fn picker(anchor: Anchor, cx: &App) -> Popover {
    let trigger = ui::icon_button(
        "accent-menu",
        IconName::Palette,
        tr(cx, "gallery-quick-theme"),
        cx,
    );
    Popover::new("pick-accent")
        .anchor(anchor)
        .offset(tokens(cx).gap * 2.)
        .rounded(tokens(cx).panel_radius)
        .p(tokens(cx).padding)
        .trigger(trigger)
        .content(|_, w, cx| {
            let t = tokens(cx);
            let width = (t.control * 6. + t.gap * 6.).max(px(266.));
            let options = palette_grid(false, 2, w, cx).gap(t.gap);
            ui::column(cx)
                .w(width)
                .gap(px(6.))
                .when(
                    w.viewport_size().height >= t.control * 4. + t.body * 3. + px(160.),
                    |s| s.child(ui::heading(tr(cx, "tn-palette"), cx)),
                )
                .child(options)
                .child(settings::accent_picker(cx).pb_0().gap_y(px(4.)))
        })
}

pub(super) fn theme(width: Pixels, copies: &Copies, w: &mut Window, cx: &mut App) -> Div {
    let t = tokens(cx);
    let color = t.colors.fill.to_hex();
    let source = Source::Color("accent-hex", t.colors.fill);
    let copy = Button::new("accent-hex")
        .h(t.control)
        .px(t.padding * 0.7)
        .rounded(t.control)
        .child(
            ui::row(cx)
                .child(div().rounded_full().size(t.caption).bg(t.colors.fill))
                .child(
                    div()
                        .text_size(t.caption)
                        .font_family(cx.theme().mono_font_family.clone())
                        .child(color.clone()),
                )
                .child(copies.color_icon(source, cx)),
        )
        .accessibility_label(format!("{} {color}", tr(cx, "gallery-copy-accent")))
        .tooltip(tr(cx, "gallery-copy-accent"))
        .on_click(copies.handler(source, move |_| color.clone()));
    let count = if width >= (t.body * 9. + t.gap) * 4. {
        4
    } else {
        2
    };
    let palettes = palette_grid(true, count, w, cx)
        .gap(t.gap + px(4.))
        .w_full();
    let accents = settings::accent_picker(cx).min_w_0().py_0();
    let accent_row = if width - t.padding * 2. < t.control * 6. + t.gap * 5. + t.body * 10. {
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
        .child(ui::card(cx).mt(t.gap).py(t.padding * 0.6).child(accent_row))
}

fn palette_grid(preview: bool, columns: u16, w: &mut Window, cx: &mut App) -> ui::Toolbar {
    let focus = w
        .use_keyed_state(("palette-focus", preview as usize), cx, |_, cx| {
            PALETTES.map(|_| cx.focus_handle())
        })
        .read(cx)
        .clone();
    let tiles = PALETTES
        .iter()
        .zip(&focus)
        .map(|(&palette, handle)| palette_option(palette, preview, cx).track_focus(handle));
    ui::Toolbar::new(if preview {
        "palettes"
    } else {
        "quick-palettes"
    })
    .aria_label(tr(cx, "tn-palette"))
    .grid()
    .grid_cols(columns)
    .children(tiles)
    .when(columns == 2, |grid| {
        // У сетки 2 × 2 обе вертикальные стрелки ведут в соседнюю строку.
        grid.on_key_down(move |event, w, cx| {
            if matches!(event.keystroke.key.as_str(), "up" | "down")
                && let Some(index) = focus.iter().position(|handle| handle.is_focused(w))
            {
                focus[(index + 2) % focus.len()].focus(w, cx);
                cx.stop_propagation();
            }
        })
    })
}

const MINIATURE: Pixels = px(76.);

/// Уменьшенное окно приложения в указанной палитре.
fn miniature(colors: ui::Colors, radius: Pixels) -> Div {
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
        .rounded(radius - px(5.))
        .bg(colors.surface)
        .gap(px(6.))
        .px(px(8.))
        .child(line(0.8).bg(colors.fill))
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
                .child(line(0.32).h(px(9.)).bg(colors.fill))
                .child(line(0.23).h(px(9.)).bg(colors.border)),
        );
    div()
        .w_full()
        .flex()
        .bg(colors.backdrop())
        .h(MINIATURE)
        .rounded(radius)
        .p(px(5.))
        .flex_shrink_0()
        .child(nav)
        .child(content)
}

fn palette_option(palette: Palette, preview: bool, cx: &App) -> Button {
    let t = tokens(cx);
    let c = t.colors;
    let current = preferences(cx).theme;
    let selected = current.palette == palette;
    let name = palette_name(palette);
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
        .text_color(if selected { c.accent } else { c.text })
        .child(div().min_w_0().truncate().child(name))
        .when(selected, |s| {
            s.child(Icon::new(IconName::CircleCheck).size(t.body))
        });
    // Рамка выбора отделена от образца зазором, чтобы палитра не меняла вид.
    let inset = px(6.);
    Button::new(("palette-tile", palette as usize))
        .ghost()
        .tab_stop(true)
        .selected(selected)
        .aria_selected(selected)
        .accessibility_label(name)
        .w_full()
        .min_w_0()
        .h(t.control
            + if preview {
                MINIATURE + inset * 2.
            } else {
                px(4.)
            })
        .p_0()
        .when(!preview, |s| {
            s.bg(if selected { c.selected } else { c.control })
        })
        .when(preview, |s| ui::raise(s, cx))
        .border_2()
        .border_color(if selected {
            c.fill
        } else {
            transparent_black()
        })
        .rounded(if preview { t.panel_radius } else { t.radius })
        .child(
            ui::column(cx)
                .w_full()
                .gap_0()
                .when(preview, |s| {
                    let sample = ui::Colors::resolve(current.palette(palette), t.dark);
                    s.child(
                        div()
                            .p(inset - px(2.))
                            .child(miniature(sample, t.panel_radius - inset)),
                    )
                })
                .child(caption),
        )
        .on_click(move |_, w, cx| update_preferences(w, cx, |p| p.theme.palette = palette))
}
