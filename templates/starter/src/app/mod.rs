use crate::features::counter::Counter;
use tnengine::{components::scroll::ScrollableElement, gpui, prelude::*};

#[cfg(feature = "updates")]
mod release;

pub fn run() -> gpui::Result<()> {
    let app = Application::new(env!("CARGO_PKG_NAME"))
        .id("com.thenofis.tn-starter")
        .version(env!("CARGO_PKG_VERSION"))
        .min_size(375., 360.)
        .theme(Theme::new().palette(Palette::Slate).accent(Accent::Blue))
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
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let compact = w.viewport_size().width < px(810.);
        let rail = if compact {
            (t.control + px(18.)).max(px(60.))
        } else {
            px(210.)
        };
        let inset = if compact { px(12.) } else { t.padding };
        let sidebar = layout::sidebar(cx).when(compact, |s| s.px_2());
        let mut menu = ui::Toolbar::new("navigation")
            .axis(gpui::Axis::Vertical)
            .aria_label(tr(cx, "app-sections"))
            .flex()
            .flex_col()
            .gap(t.gap)
            .when(compact, |s| s.items_center());
        for (page, icon, key) in [
            (Page::Counter, IconName::Plus, "app-counter"),
            (Page::Settings, IconName::Settings, "tn-settings"),
        ] {
            let selected = self.page == page;
            let button = if compact {
                ui::icon_button(key, icon, tr(cx, key), cx)
                    .size(t.control.max(px(38.)))
                    .selected(selected)
                    .aria_selected(selected)
                    .when(selected, |s| {
                        s.bg(t.colors.selected).text_color(t.colors.accent)
                    })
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
                #[cfg(feature = "desktop")]
                let extra = ui::column(cx).child(extra).child(self.autostart.clone());
                let body = ui::column(cx)
                    .p(inset)
                    .w_full()
                    .max_w(px(960.))
                    .mx_auto()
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
        layout::split(rail, sidebar.child(menu), content, cx)
    }
}
