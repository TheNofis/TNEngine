use super::{Example, HEIGHT, Playground, Style, field_text, stage_header};
use crate::copy::Source;
use std::sync::Arc;
use tnengine::{
    components::{
        ActiveTheme, Colorize,
        live_region::LiveRegion,
        progress::{Progress, ProgressCircle},
    },
    gpui::{
        Bounds, Div, Hsla, Image, ImageFormat, ObjectFit, Pixels, Role, StyledImage, canvas, fill,
        img, point, size,
    },
    prelude::*,
};

const LAKE: &str = include_str!("../../assets/lake.svg");
const NARROW: Pixels = px(280.);
const FULL: Pixels = px(416.);

/// Для карточки достаточно одного прозрачного слоя. Небо и вода пропускают
/// цвет подложки, поэтому при смене акцента GPUI не декодирует SVG заново.
pub(super) fn cover() -> Arc<Image> {
    let svg = LAKE.replace("currentColor", "none").replacen(
        r#"width="1200" height="500""#,
        r#"width="528" height="220""#,
        1,
    );
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
}

fn exported_svg(tint: Hsla) -> String {
    LAKE.replace("currentColor", &tint.to_hex())
}

/// Фактическая ширина области образца без внутренних отступов холста.
fn frame_width(available: Pixels, narrow: bool, t: ui::Tokens) -> Pixels {
    let limit = if narrow { NARROW } else { FULL };
    (available - t.padding * 2.).floor().clamp(px(0.), limit)
}

impl Playground {
    pub(super) fn preview(&self, width: Pixels, side_by_side: bool, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let frame = frame_width(width, self.narrow, t);
        let can_narrow = frame_width(width, false, t) > NARROW;
        let toolbar = self.preview_controls(frame, can_narrow, side_by_side, cx);
        let content = match self.example {
            Example::Card => self.card(frame, cx),
            Example::Button => self.button(cx),
            Example::Progress => self.indicator(cx),
        };
        // Резервируем место для двух строк подписи и кнопки в узкой карточке.
        // При смене образца панель оформления остаётся на месте.
        let min_height = if side_by_side {
            px(HEIGHT) + (t.heading + t.caption) * 1.5 + t.padding * 4. + t.control + t.gap + px(4.)
        } else {
            px(144.) + t.padding * 2.
        };
        let surface = div()
            .flex()
            .relative()
            .min_w_0()
            .min_h(min_height)
            .flex_grow(1.)
            .flex_shrink_0()
            .py(t.padding)
            .items_center()
            .justify_center()
            .bg(t.colors.sidebar)
            .when(self.grid, |s| {
                s.child(dot_grid(t.colors.muted.opacity(0.32)))
            })
            .child(
                ui::row(cx)
                    .justify_center()
                    .w(frame)
                    .min_w_0()
                    .child(content),
            );
        ui::column(cx)
            .min_w_0()
            .gap_0()
            .child(toolbar)
            .child(surface)
    }

    fn preview_controls(
        &self,
        frame: Pixels,
        can_narrow: bool,
        side_by_side: bool,
        cx: &Context<Self>,
    ) -> Div {
        let t = tokens(cx);
        let buttons = [
            (false, IconName::Monitor, "gallery-wide"),
            (true, IconName::Smartphone, "gallery-narrow"),
        ]
        .into_iter()
        .filter(|_| can_narrow)
        .map(|(narrow, icon, key)| {
            ui::icon_button(key, icon, tr(cx, key), cx)
                .selected(self.narrow == narrow)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.narrow = narrow;
                    cx.notify();
                }))
        });
        let controls = ui::choice_group(
            "preview-width",
            format!(
                "{} · {:.0} px",
                tr(cx, "gallery-preview-width"),
                frame.as_f32()
            ),
            buttons,
            cx,
        )
        .border_0()
        .p_0()
        .gap(px(4.))
        .when(!can_narrow, |s| {
            s.child(
                Icon::new(IconName::MoveHorizontal)
                    .size(t.body)
                    .text_color(t.colors.muted),
            )
        })
        .child(
            ui::caption(format!("{:.0} px", frame.as_f32()), cx)
                .pl(t.gap)
                .font_family(cx.theme().mono_font_family.clone()),
        );
        let grid = ui::icon_button(
            "preview-grid",
            IconName::Grid3x3,
            tr(cx, "gallery-grid"),
            cx,
        )
        .selected(self.grid)
        .toggled(self.grid)
        .when(self.grid, |s| {
            s.bg(t.colors.selected).text_color(t.colors.accent)
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.grid = !this.grid;
            cx.notify();
        }));
        let actions = ui::row(cx).gap_1().child(grid).when(!side_by_side, |s| {
            s.child(
                ui::icon_button(
                    "to-inspector",
                    IconName::ArrowDown,
                    tr(cx, "gallery-to-properties"),
                    cx,
                )
                .track_focus(&self.to_inspector)
                .on_click(cx.listener(|this, _, w, cx| {
                    this.to_preview.focus(w, cx);
                    this.inspector_anchor.scroll_to(w, cx);
                    w.on_next_frame(|w, _| w.refresh());
                })),
            )
        });
        stage_header(cx).px(t.gap).child(controls).child(actions)
    }

    fn card(&self, width: Pixels, cx: &App) -> Div {
        let t = tokens(cx);
        let title = field_text(&self.title, "gallery-lake", cx);
        let height = self.height.read(cx).value().start();
        // На тёмном пейзаже в обоих режимах используется светлый оттенок.
        let tint = ui::theme::accent_color(preferences(cx).theme.accent, true);
        let image = img(self.cover.clone())
            .object_fit(ObjectFit::Cover)
            .w_full()
            .h(px(height))
            .flex_shrink_0()
            .bg(tint)
            .rounded_t(t.panel_radius);
        // Img не передаёт роль в AccessKit. Даём описанию те же границы,
        // сохраняя исходную область обрезки рисунка при любом масштабе.
        let description = div()
            .id("cover")
            .role(Role::Image)
            .aria_label(format!("{title}. {}", tr(cx, "gallery-landscape")))
            .when(self.show_size, |s| s.aria_description("1200 × 500 px"))
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(height));
        let details = ui::column(cx)
            .line_height(tnengine::gpui::relative(1.5))
            .gap(px(2.))
            .min_w_0()
            .flex_1()
            .child(ui::heading(title, cx).truncate())
            .when(self.show_size, |s| {
                s.child(ui::caption("1200 × 500 px", cx))
            });
        let source = Source::Cover(tint);
        let copied = self.copies.active(source, cx);
        let label = if copied && !self.copy_icon {
            "gallery-copied-svg"
        } else {
            "gallery-copy-svg"
        };
        let copy = ui::button("copy-cover", tr(cx, label), cx)
            .primary()
            .accessibility_label(tr(cx, "gallery-copy-svg"))
            .when(self.copy_icon, |s| {
                s.icon(if copied {
                    IconName::Check
                } else {
                    IconName::Copy
                })
            })
            .on_click(self.copies.handler(source, move |_| exported_svg(tint)));
        let two_rows = width < (t.body * 21.).max(px(312.));
        let summary = ui::row(cx)
            .p(t.padding)
            .justify_between()
            .when(two_rows, |s| s.flex_col().items_start())
            .child(details.when(two_rows, |s| s.flex_none().w_full()))
            .child(copy.when(two_rows, |s| s.w_full()));
        ui::card(cx)
            .relative()
            .gap_0()
            .p_0()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .shadow_md()
            .child(image)
            .child(description)
            .child(summary)
    }

    fn button(&self, cx: &mut Context<Self>) -> Div {
        let label = field_text(&self.label, "gallery-save", cx);
        let action = ui::button("test-button", label, cx)
            .when(!self.button.hide_icon, |s| s.icon(IconName::Save))
            .disabled(self.button.disabled)
            .max_w_full()
            .px(tokens(cx).padding)
            .on_click(cx.listener(|this, _, _, cx| {
                this.button.clicks = this.button.clicks.saturating_add(1);
                cx.notify();
            }));
        let action = match self.button.style {
            Style::Filled => action.primary(),
            Style::Outline => action.primary().outline(),
            Style::Ghost => action.ghost(),
        };
        let t = tokens(cx);
        let clicks = format!(
            "{} · {}",
            tr(cx, "gallery-button-clicked"),
            self.button.clicks
        );
        ui::column(cx)
            .min_w_0()
            .max_w_full()
            .items_center()
            .gap(t.padding)
            .child(action)
            .child(
                LiveRegion::new("button-count", clicks)
                    .text_size(t.caption)
                    .text_color(t.colors.muted),
            )
    }

    fn indicator(&self, cx: &App) -> Div {
        let t = tokens(cx);
        let value = self.progress.read(cx).value().start();
        let label = tr(cx, "gallery-demo-progress");
        let text = ui::heading(format!("{value:.0}%"), cx);
        let demo = ui::column(cx).items_center().w_full().gap(t.padding);
        if self.circle {
            demo.child(
                ProgressCircle::new("circle-demo")
                    .size(px(112.))
                    .value(value)
                    .color(t.colors.accent)
                    .accessibility_label(label)
                    .when(self.percent, |s| s.child(text)),
            )
        } else {
            demo.child(
                Progress::new("line-demo")
                    .value(value)
                    .large()
                    .color(t.colors.accent)
                    .accessibility_label(label),
            )
            .when(self.percent, |s| s.child(text))
        }
    }
}

fn dot_grid(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let step = px(16.);
            let mut y = bounds.top() + step / 2.;
            while y < bounds.bottom() {
                let mut x = bounds.left() + step / 2.;
                while x < bounds.right() {
                    w.paint_quad(fill(
                        Bounds::new(point(x, y), size(px(1.5), px(1.5))),
                        color,
                    ));
                    x += step;
                }
                y += step;
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Layout;

    #[test]
    fn preview_fits_the_canvas_in_both_modes() {
        for density in [Density::Compact, Density::Normal, Density::Comfortable] {
            for font_size in 12..=20 {
                let t = ui::Tokens::resolve(
                    Theme {
                        density,
                        font_size,
                        ..Theme::default()
                    },
                    true,
                );
                for width in 375..=1920 {
                    let layout = Layout::new(px(width as f32), t);
                    let space = layout.content - layout.inspector.unwrap_or_default() - px(2.);
                    let full = frame_width(space, false, t);
                    let narrow = frame_width(space, true, t);
                    assert!(full + t.padding * 2. <= space);
                    assert!(full <= FULL);
                    assert_eq!(narrow, full.min(NARROW));
                    assert!(narrow >= px(240.));
                }
            }
        }
    }

    #[test]
    fn preview_tints_only_the_background() {
        let image = cover();
        let svg = std::str::from_utf8(&image.bytes).unwrap();
        assert_eq!(LAKE.matches("currentColor").count(), 1);
        assert!(!svg.contains("currentColor"));
        assert!(svg.contains(r#"<path fill="none" d="M0 0h1200v500H0Z"/>"#));
        assert!(svg.contains(r#"viewBox="0 0 1200 500""#));
    }

    #[test]
    fn copied_cover_matches_the_resolved_accent() {
        for accent in [
            Accent::Blue,
            Accent::Amber,
            Accent::Green,
            Accent::Violet,
            Accent::Rose,
            Accent::Teal,
        ] {
            let tint = ui::theme::accent_color(accent, true);
            let svg = exported_svg(tint);
            assert!(svg.contains(&format!("fill=\"{}\"", tint.to_hex())));
            assert!(!svg.contains("currentColor"));
            assert!(svg.contains("viewBox=\"0 0 1200 500\""));
            assert!(svg.contains(r#"width="1200" height="500""#));
        }
    }
}
