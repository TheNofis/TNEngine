use crate::features::counter::Counter;
use tnengine::{components::scroll::ScrollableElement, gpui, prelude::*};

pub fn run() -> gpui::Result<()> {
    Application::new(env!("CARGO_PKG_NAME"))
        .id("com.thenofis.tn-starter")
        .version(env!("CARGO_PKG_VERSION"))
        .theme(Theme::new().palette(Palette::Slate).accent(Accent::Blue))
        .locale("en", include_str!("../../locales/en.ftl"))
        .locale("ru", include_str!("../../locales/ru.ftl"))
        .run(Workspace::new)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Counter,
    Settings,
}

struct Workspace {
    page: Page,
    counter: Entity<Counter>,
}

impl Workspace {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Counter,
            counter: cx.new(|_| Counter::default()),
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = w.viewport_size().width < px(810.);
        let mut menu = layout::sidebar(cx).when(compact, |s| s.items_center().px_2());
        for (page, icon, key) in [
            (Page::Counter, IconName::Plus, "app-counter"),
            (Page::Settings, IconName::Settings, "tn-settings"),
        ] {
            let selected = self.page == page;
            let button = if compact {
                ui::icon_button(key, icon, tr(cx, key), cx)
                    .aria_selected(selected)
                    .when(selected, |s| s.bg(tokens(cx).colors.selected))
            } else {
                layout::nav_item(key, icon, tr(cx, key), selected, cx)
            };
            menu = menu.child(button.on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            })));
        }

        let content = match self.page {
            Page::Counter => self.counter.clone().into_any_element(),
            Page::Settings => {
                let extra = settings::switch_row("counter.step", tr(cx, "app-step"), cx);
                let body = ui::column(cx)
                    .p(tokens(cx).padding)
                    .child(ui::title(tr(cx, "tn-settings"), cx))
                    .child(settings::page(cx, extra));
                div()
                    .id("settings")
                    .size_full()
                    .child(body)
                    .overflow_y_scrollbar()
                    .into_any_element()
            }
        };
        layout::split(if compact { px(72.) } else { px(210.) }, menu, content, cx)
    }
}
