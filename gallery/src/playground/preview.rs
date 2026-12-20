use super::{Example, Playground, Style, field_text};
use crate::samples::hex;
use std::sync::Arc;
use tnengine::{
    components::progress::{Progress, ProgressCircle},
    gpui::{
        Bounds, ClipboardItem, Div, Hsla, Image, ImageFormat, ObjectFit, Pixels, Role, StyledImage,
        canvas, fill, img, point, size,
    },
    prelude::*,
};

const LAKE: &str = include_str!("../../assets/lake.svg");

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
    LAKE.replace("currentColor", &hex(tint))
}

impl Playground {
    pub(super) fn preview(&self, width: Pixels, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let inset = ((width - px(352.)) / 2.).clamp(px(12.), px(32.));
        let content = match self.example {
            Example::Card => self.card(width - inset * 2., cx),
            Example::Button => self.button(cx),
            Example::Progress => self.indicator(cx),
        };
        let dots = t.colors.muted.opacity(0.27);
        let grid = canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let step = px(16.);
                let mut y = bounds.top() + step / 2.;
                while y < bounds.bottom() {
                    let mut x = bounds.left() + step / 2.;
                    while x < bounds.right() {
                        w.paint_quad(fill(Bounds::new(point(x, y), size(px(1.5), px(1.5))), dots));
                        x += step;
                    }
                    y += step;
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();
        div()
            .flex()
            .relative()
            .min_w_0()
            .min_h(if width < px(390.) { px(236.) } else { px(312.) })
            .px(inset)
            .py(inset.max(px(20.)))
            .items_center()
            .justify_center()
            .bg(t.colors.sidebar)
            .child(grid)
            .child(content)
    }

    fn card(&self, width: Pixels, cx: &App) -> Div {
        let t = tokens(cx);
        let title = field_text(&self.title, "gallery-lake", cx);
        let height = self.height.read(cx).value().start();
        // На тёмном пейзаже в обоих режимах используется светлый оттенок.
        let tint = ui::theme::accent_color(preferences(cx).theme.accent, true);
        let image = img(self.cover.clone())
            .id("cover")
            .role(Role::Image)
            .aria_label(tr(cx, "gallery-landscape"))
            .object_fit(ObjectFit::Cover)
            .w_full()
            .h(px(height))
            .flex_shrink_0()
            .bg(tint)
            .rounded_t(t.panel_radius);
        let details = ui::column(cx)
            .gap(px(2.))
            .min_w_0()
            .flex_1()
            .child(ui::heading(title, cx).truncate())
            .when(self.show_size, |s| {
                s.child(ui::caption("1200 × 500 px", cx))
            });
        let copy = ui::button("copy-cover", tr(cx, "gallery-copy-svg"), cx)
            .primary()
            .when(self.copy_icon, |s| s.icon(IconName::Copy))
            .on_click(move |_, w, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(exported_svg(tint)));
                ui::notify(tr(cx, "gallery-copied-svg"), w, cx);
            });
        let two_rows = width.min(px(388.)) < t.body * 21.;
        let summary = ui::row(cx)
            .p(t.padding)
            .justify_between()
            .when(two_rows, |s| s.flex_col().items_start())
            .child(details.when(two_rows, |s| s.flex_none().w_full()))
            .child(copy.when(two_rows, |s| s.w_full()));
        ui::card(cx)
            .gap_0()
            .p_0()
            .w_full()
            .max_w(px(388.))
            .min_w_0()
            .overflow_hidden()
            .shadow_md()
            .child(image)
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
        ui::column(cx)
            .min_w_0()
            .max_w_full()
            .items_center()
            .gap(tokens(cx).padding)
            .child(action)
            .child(ui::caption(
                format!(
                    "{} · {}",
                    tr(cx, "gallery-button-clicked"),
                    self.button.clicks
                ),
                cx,
            ))
    }

    fn indicator(&self, cx: &App) -> Div {
        let t = tokens(cx);
        let value = self.progress.read(cx).value().start();
        let label = tr(cx, "gallery-demo-progress");
        let text = ui::heading(format!("{value:.0}%"), cx);
        let demo = ui::column(cx)
            .items_center()
            .w_full()
            .max_w(px(320.))
            .gap(t.padding);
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

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(svg.contains(&format!("fill=\"{}\"", hex(tint))));
            assert!(!svg.contains("currentColor"));
            assert!(svg.contains("viewBox=\"0 0 1200 500\""));
            assert!(svg.contains(r#"width="1200" height="500""#));
        }
    }
}
