use super::{Example, Playground, Style, cover, field_text};
use crate::copy::Source;
use tnengine::{
    components::{
        ActiveTheme,
        live_region::LiveRegion,
        progress::{Progress, ProgressCircle},
    },
    gpui::{Div, MouseMoveEvent, Pixels, Point, Role, Stateful, point},
    prelude::*,
};

const NARROW: Pixels = px(280.);
const FULL: Pixels = px(470.);

/// Есть ли разница между широким и узким видом.
pub(super) fn can_narrow(available: Pixels) -> bool {
    available > NARROW
}

/// Ширина образца на сцене.
fn frame_width(available: Pixels, narrow: bool) -> Pixels {
    available.floor().min(if narrow { NARROW } else { FULL })
}

impl Playground {
    pub(super) fn preview(
        &self,
        width: Pixels,
        stage: Option<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let full = frame_width(width, false);
        let narrow = frame_width(width, true);
        // Анимируем долю сужения, а не ширину. При изменении окна образец не отстаёт.
        let motion = &cx.theme().motion;
        let policy = ui::Transition::new(motion.duration_slow).easing(motion.easing_move.clone());
        let share = ui::transition(
            "preview-narrow",
            if self.narrow { 1_f32 } else { 0. },
            policy,
            w,
            cx,
        );
        let frame = (full + (narrow - full) * share).round();
        let content = match self.example {
            Example::Card => self.card(frame, w, cx),
            Example::Button => self.button(cx),
            Example::Progress => self.indicator(cx),
        };
        div()
            .id("stage")
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, w, cx| {
                let size = w.viewport_size();
                this.look(
                    point(
                        event.position.x / size.width * 2. - 1.,
                        event.position.y / size.height * 2. - 1.,
                    ),
                    cx,
                );
            }))
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !over {
                    this.look(Point::default(), cx);
                }
            }))
            .flex()
            .min_w_0()
            .items_center()
            .justify_center()
            // Образец стоит в центре свободного места между шапкой и доком.
            .when_some(stage, |s, height| s.min_h(height))
            .child(
                ui::row(cx)
                    .justify_center()
                    .w(frame)
                    .min_w_0()
                    .child(content),
            )
    }

    /// Обложка поворачивается за указателем, пока он над сценой.
    fn look(&mut self, gaze: Point<f32>, cx: &mut Context<Self>) {
        if self.example == Example::Card && self.gaze != gaze && tokens(cx).animations {
            self.gaze = gaze;
            cx.notify();
        }
    }

    fn card(&self, width: Pixels, w: &mut Window, cx: &mut App) -> Div {
        let t = tokens(cx);
        let title = field_text(&self.title, "gallery-lake", cx);
        let height = self.height.read(cx).value().start();
        // Рисунок вложен в карточку с полем, его скругление концентрично ей.
        let inset = px(10.);
        let image = self.cover.view(px(height), self.gaze, w, cx);
        // Планы рисунка обрезаны прямоугольником. Рамка цвета карточки
        // закрывает его углы и даёт внутреннее скругление.
        let mask = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(height) + inset * 2.)
            .border(inset)
            .border_color(t.colors.surface)
            .rounded(t.panel_radius);
        let landscape = if t.dark {
            "gallery-landscape-night"
        } else {
            "gallery-landscape"
        };
        // Img не передаёт роль в AccessKit. Даём описанию те же границы,
        // сохраняя исходную область обрезки рисунка при любом масштабе.
        let description = div()
            .id("cover")
            .role(Role::Image)
            .aria_label(format!("{title}. {}", tr(cx, landscape)))
            .when(self.show_size, |s| s.aria_description("1200 × 500 px"))
            .absolute()
            .top(inset)
            .left(inset)
            .right(inset)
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
        let source = Source::Cover;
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
            .on_click(
                self.copies
                    .handler(source, |cx| cover::source(tokens(cx).dark).to_owned()),
            );
        let two_rows = width < (t.body * 21.).max(px(312.));
        let summary = ui::row(cx)
            .px(t.padding * 0.5)
            .pt(t.padding * 0.8)
            .pb(t.padding * 0.4)
            .justify_between()
            .when(two_rows, |s| s.flex_col().items_start())
            .child(details.when(two_rows, |s| s.flex_none().w_full()))
            .child(copy.when(two_rows, |s| s.w_full()));
        ui::card(cx)
            .relative()
            .gap_0()
            .p(inset)
            .w_full()
            .min_w_0()
            .child(image)
            .child(mask)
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
        ui::card(cx)
            .w_full()
            .min_w_0()
            .items_center()
            .p(t.padding * 1.5)
            .pt(t.padding * 2.5)
            .gap(t.padding * 1.5)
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
        let demo = ui::card(cx)
            .items_center()
            .w_full()
            .gap(t.padding)
            .p(t.padding * 1.5);
        if self.circle {
            demo.child(
                ProgressCircle::new("circle-demo")
                    .size(px(112.))
                    .value(value)
                    .color(t.colors.fill)
                    .accessibility_label(label)
                    .when(self.percent, |s| s.child(text)),
            )
        } else {
            demo.child(
                Progress::new("line-demo")
                    .value(value)
                    .large()
                    .color(t.colors.fill)
                    .accessibility_label(label),
            )
            .when(self.percent, |s| s.child(text))
        }
    }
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
                    let side = layout.inspector.map_or(px(0.), |w| w + Layout::GUTTER);
                    let space = layout.content - side;
                    let full = frame_width(space, false);
                    let narrow = frame_width(space, true);
                    assert!(full <= space);
                    assert!(full <= FULL);
                    assert_eq!(narrow, full.min(NARROW));
                    assert!(narrow >= px(240.));
                }
            }
        }
    }
}
