//! Справочник текущей темы. Имена цветов совпадают с полями `ui::Colors`.
use super::copy::{Copies, Source};
use tnengine::{
    components::{ActiveTheme, Colorize, button::Button},
    gpui::{Axis, Div, FontWeight, Hsla, Pixels},
    prelude::*,
};

type Swatch = (&'static str, Hsla);

fn colors(c: ui::Colors) -> [Vec<Swatch>; 2] {
    [
        vec![
            ("background", c.background),
            ("horizon", c.horizon),
            ("surface", c.surface),
            ("sidebar", c.sidebar),
            ("control", c.control),
            ("hover", c.hover),
            ("selected", c.selected),
            ("border", c.border),
        ],
        vec![
            ("text", c.text),
            ("muted", c.muted),
            ("accent", c.accent),
            ("fill", c.fill),
            ("on_accent", c.on_accent),
            ("success", c.success),
            ("warning", c.warning),
            ("danger", c.danger),
        ],
    ]
}

fn palette_text(c: ui::Colors) -> String {
    colors(c)
        .into_iter()
        .flatten()
        .map(|(name, color)| format!("{name}\t{}", color.to_hex()))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn copy_palette(copies: &Copies, cx: &App) -> Button {
    let c = tokens(cx).colors;
    let source = Source::Palette(c.background, c.accent);
    let copied = copies.active(source, cx);
    ui::raise(
        ui::button("copy-palette", tr(cx, "gallery-copy-palette"), cx),
        cx,
    )
    .icon(if copied {
        IconName::Check
    } else {
        IconName::ClipboardCopy
    })
    .when(copied, |b| b.text_color(c.success))
    .on_click(copies.handler(source, |cx| palette_text(tokens(cx).colors)))
}

fn swatch((name, color): Swatch, stacked: bool, copies: &Copies, cx: &App) -> Button {
    let t = tokens(cx);
    let source = Source::Color(name, color);
    let value = color.to_hex();
    let label = format!("{} {name} · {value}", tr(cx, "gallery-copy"));
    let sample = div()
        .h(t.control - px(6.))
        .w(t.control + t.gap)
        .flex_shrink_0()
        .rounded(t.radius)
        .border_1()
        .border_color(t.colors.text.opacity(0.18))
        .bg(color);
    let legend = ui::row(cx)
        .min_w_0()
        .flex_1()
        .justify_between()
        .when(stacked, |s| s.flex_col().items_start().gap_0())
        .child(div().text_size(t.body).child(name))
        .child(ui::caption(value.clone(), cx).font_family(cx.theme().mono_font_family.clone()));
    Button::new(name)
        .ghost()
        .accessibility_label(label.clone())
        .tooltip(label)
        .h(t.control + t.gap)
        .when(stacked, |s| s.h(t.body * 3. + t.gap))
        .w_full()
        .px(t.gap)
        .child(
            ui::row(cx)
                .w_full()
                .gap(t.gap)
                .child(sample)
                .child(legend)
                .child(copies.color_icon(source, cx)),
        )
        .on_click(copies.handler(source, move |_| value.clone()))
}

fn color_group(
    title: &'static str,
    group: Vec<Swatch>,
    stacked: bool,
    copies: &Copies,
    cx: &App,
) -> Div {
    let t = tokens(cx);
    let rows = ui::Toolbar::new(title)
        .axis(Axis::Vertical)
        .aria_label(tr(cx, title))
        .flex()
        .flex_col()
        .children(
            group
                .into_iter()
                .map(|item| swatch(item, stacked, copies, cx)),
        );
    ui::column(cx)
        .min_w_0()
        .child(ui::heading(tr(cx, title), cx))
        .child(ui::card(cx).p(t.gap).child(rows))
}

fn typography(width: Pixels, cx: &App) -> Div {
    let t = tokens(cx);
    let rows = [
        (
            ui::title(tr(cx, "gallery-title"), cx),
            t.title,
            FontWeight::SEMIBOLD,
        ),
        (
            ui::heading(tr(cx, "gallery-heading"), cx),
            t.heading,
            FontWeight::SEMIBOLD,
        ),
        (
            div().text_size(t.body).child(tr(cx, "gallery-body")),
            t.body,
            FontWeight::NORMAL,
        ),
        (
            ui::caption(tr(cx, "gallery-caption"), cx),
            t.caption,
            FontWeight::NORMAL,
        ),
    ];
    let stacked = width < t.title * 13. + t.body * 9.;
    let theme = cx.theme();
    ui::column(cx)
        .child(
            ui::row(cx)
                .flex_wrap()
                .justify_between()
                .child(ui::heading(tr(cx, "gallery-typography"), cx))
                .child(ui::caption(theme.font_family.clone(), cx)),
        )
        .child(ui::divider(cx))
        .children(rows.map(|(example, size, weight)| {
            let properties = format!("{:.0} px  ·  {:.0}", size.as_f32(), weight.0);
            ui::row(cx)
                .justify_between()
                .when(stacked, |s| s.flex_col().items_start().gap_0())
                .child(example.min_w_0())
                .child(
                    ui::caption(properties, cx)
                        .font_family(theme.mono_font_family.clone())
                        .flex_shrink_0(),
                )
        }))
}

pub(super) fn page(width: Pixels, copies: &Copies, cx: &App) -> Div {
    let t = tokens(cx);
    let [surfaces, foreground] = colors(t.colors);
    // В строке должны уместиться образец, «background», семь знаков HEX и иконка.
    let row_width = t.control + t.gap * 6. + t.body * 7. + t.caption * 4.5 + px(12.);
    let stacked = width < row_width;
    let cols = if width >= row_width.max(t.body * 18.) * 2. + t.padding {
        2
    } else {
        1
    };
    ui::column(cx)
        .gap(t.padding + t.gap)
        .child(
            div()
                .grid()
                .grid_cols(cols)
                .gap(t.padding)
                .child(color_group(
                    "gallery-surfaces",
                    surfaces,
                    stacked,
                    copies,
                    cx,
                ))
                .child(color_group(
                    "gallery-foreground",
                    foreground,
                    stacked,
                    copies,
                    cx,
                )),
        )
        .child(
            ui::card(cx)
                .p(t.padding * 1.25)
                .child(typography(width, cx)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn copied_palette_has_distinct_names_and_live_values() {
        for dark in [false, true] {
            let theme = Theme::new()
                .palette(Palette::Midnight)
                .accent(Accent::Amber);
            let c = ui::Colors::resolve(theme, dark);
            let export = palette_text(c);
            let keys = export
                .lines()
                .map(|line| line.split_once('\t').unwrap())
                .collect::<BTreeMap<_, _>>();
            assert_eq!(keys.len(), 16);
            assert_eq!(keys["background"], if dark { "#12163A" } else { "#E0E2FB" });
            assert_eq!(keys["accent"], if dark { "#F7B93E" } else { "#8A4A00" });
            assert_eq!(keys["on_accent"], c.on_accent.to_hex());
            assert_eq!(keys["selected"], c.selected.to_hex());
            assert_eq!(keys["warning"], keys["accent"]);
        }
    }
}
