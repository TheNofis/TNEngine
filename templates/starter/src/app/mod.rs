use crate::features::counter::{Counter, step_picker};
use tnengine::{components::scroll::ScrollableElement, gpui, prelude::*};

#[cfg(feature = "updates")]
mod release;

pub fn run() -> gpui::Result<()> {
    let app = Application::new(env!("CARGO_PKG_NAME"))
        .id("com.thenofis.tn-starter")
        .version(env!("CARGO_PKG_VERSION"))
        .min_size(375., 360.)
        .theme(Theme::new().palette(Palette::Slate).accent(Accent::Coral))
        .locale("en", include_str!("../../locales/en.ftl"))
        .locale("ru", include_str!("../../locales/ru.ftl"));
    #[cfg(feature = "updates")]
    let app = release::configure(app)?;
    app.run(Workspace::new)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Counter,
    Settings,
}

struct Workspace {
    page: Page,
    counter: Entity<Counter>,
    #[cfg(feature = "desktop")]
    autostart: Entity<desktop::AutostartSetting>,
}

impl Workspace {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Counter,
            counter: cx.new(|_| Counter::default()),
            #[cfg(feature = "desktop")]
            autostart: cx.new(desktop::AutostartSetting::new),
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let items = [
            (Page::Counter, IconName::Plus, "app-counter"),
            (Page::Settings, IconName::Settings, "tn-settings"),
        ]
        .map(|(page, icon, key)| {
            layout::nav_icon(key, icon, tr(cx, key), self.page == page, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                },
            ))
        });
        let dock = layout::dock("navigation", tr(cx, "app-sections"), items, cx);

        let content = match self.page {
            Page::Counter => self.counter.clone().into_any_element(),
            Page::Settings => {
                let extra = step_picker(cx);
                #[cfg(feature = "desktop")]
                let extra = ui::column(cx).child(extra).child(self.autostart.clone());
                let body = ui::column(cx)
                    .px(layout::margin(cx))
                    .pt(t.padding * 1.25)
                    .pb(layout::dock_space(cx))
                    .gap(t.padding)
                    .w_full()
                    .max_w(px(760.))
                    .mx_auto()
                    .child(ui::title(tr(cx, "tn-settings"), cx))
                    .child(ui::card(cx).child(settings::page(cx, extra)));
                div()
                    .id("settings")
                    .role(gpui::Role::Main)
                    .aria_label(tr(cx, "tn-settings"))
                    .size_full()
                    .child(body)
                    .overflow_y_scrollbar()
                    .into_any_element()
            }
        };
        layout::docked(content, dock, cx)
    }
}
