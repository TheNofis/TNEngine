//! Проверяет абсолютные пути в макросах GPUI и совпадение типов с фасадом.
use tnengine::gpui;
use tnengine::prelude::*;

gpui::actions!(starter, [CheckAction]);

#[derive(gpui::IntoElement)]
struct Sample;

impl RenderOnce for Sample {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
    }
}

#[test]
fn application_macros_share_the_engine_types() {
    fn element(_: impl IntoElement) {}
    element(Sample);
    let _: &dyn gpui::Action = &CheckAction;
}
