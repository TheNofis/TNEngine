//! Живая обложка: рисунок разобран на планы, которые сдвигаются за указателем.
use std::sync::Arc;
use tnengine::{
    components::ActiveTheme,
    gpui::{Div, Image, ImageFormat, ObjectFit, Pixels, Point, StyledImage, img},
    prelude::*,
};

const DAY: &str = include_str!("../../assets/lake.svg");
const NIGHT: &str = include_str!("../../assets/lake-night.svg");
/// Разделяет планы внутри SVG, от дальнего к ближнему.
const MARK: &str = "<!-- layer -->";
/// Насколько каждый план следует за указателем.
const DEPTH: [f32; 4] = [0.15, 0.35, 0.6, 1.];
/// Наибольший сдвиг ближнего плана. На столько же рисунок шире рамки.
const REACH: Pixels = px(14.);

type Planes = [Arc<Image>; DEPTH.len()];

#[derive(Clone)]
pub(super) struct Cover {
    day: Planes,
    night: Planes,
}

/// Рисунок целиком для копирования: дневной или ночной, как на экране.
pub(super) fn source(dark: bool) -> &'static str {
    if dark { NIGHT } else { DAY }
}

/// Меньший исходный размер ограничивает растр. Пропорции рисунка те же.
fn planes(svg: &str) -> Planes {
    let small = svg.replacen(
        r#"width="1200" height="500""#,
        r#"width="600" height="250""#,
        1,
    );
    let mut parts = small.trim_end().trim_end_matches("</svg>").split(MARK);
    let head = parts.next().unwrap_or_default();
    let parts = parts.collect::<Vec<_>>();
    std::array::from_fn(|i| {
        let svg = format!("{head}{}</svg>", parts[i]);
        Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
    })
}

impl Cover {
    pub(super) fn new() -> Self {
        Self {
            day: planes(DAY),
            night: planes(NIGHT),
        }
    }

    /// Рисунок заданной высоты. `gaze` задаёт место указателя от −1 до 1 по осям.
    pub(super) fn view(
        &self,
        height: Pixels,
        gaze: Point<f32>,
        w: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = tokens(cx);
        let motion = &cx.theme().motion;
        let follow = motion.spring_move;
        let fade = ui::Transition::new(motion.duration_slow * 2).easing(motion.easing_move.clone());
        let gaze = if t.animations { gaze } else { Point::default() };
        let x = ui::spring("gaze-x", gaze.x, follow, w, cx);
        let y = ui::spring("gaze-y", gaze.y, follow, w, cx);
        let night = ui::transition("night", if t.dark { 1_f32 } else { 0. }, fade, w, cx);
        let scene =
            |planes: &Planes| {
                div().absolute().top_0().left_0().size_full().children(
                    planes.iter().zip(DEPTH).map(|(plane, depth)| {
                        let (dx, dy) = (REACH * (x * depth), REACH * (y * depth * 0.4));
                        img(plane.clone())
                            .object_fit(ObjectFit::Cover)
                            .absolute()
                            .left(-REACH - dx)
                            .right(-REACH + dx)
                            .top(-REACH - dy)
                            .h(height + REACH * 2.)
                    }),
                )
            };
        div()
            .relative()
            .overflow_hidden()
            .w_full()
            .h(height)
            .flex_shrink_0()
            // День остаётся под ночью, поэтому при смене темы нет пустого кадра.
            .child(scene(&self.day))
            .when(night > 0., |s| s.child(scene(&self.night).opacity(night)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_drawings_split_into_complete_planes() {
        for svg in [DAY, NIGHT] {
            assert!(svg.contains(r#"width="1200" height="500""#));
            assert_eq!(svg.matches(MARK).count(), DEPTH.len());
            for plane in planes(svg) {
                let plane = std::str::from_utf8(&plane.bytes).unwrap();
                assert!(plane.contains(r#"viewBox="0 0 1200 500""#));
                assert!(plane.contains(r#"width="600""#));
                assert_eq!(plane.matches("</svg>").count(), 1);
                assert_eq!(plane.matches("<defs>").count(), 1);
            }
        }
    }
}
