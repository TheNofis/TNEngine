use super::Timer;
use tnengine::{
    desktop::{Desktop, DesktopEvent, Shortcut, Status, Tray},
    gpui::Div,
    prelude::*,
};

impl Timer {
    pub(super) fn connect_desktop(w: &mut Window, cx: &mut Context<Self>) -> Entity<Desktop> {
        let desktop = cx.new(|_| Desktop::default());
        cx.observe(&desktop, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&desktop, w, |this, _, event: &DesktopEvent, w, cx| {
            if matches!(event, DesktopEvent::Menu(id) if id == "stop") {
                this.stop(cx);
                return;
            }
            this.settings = false;
            cx.activate(true);
            w.activate_window();
            cx.notify();
        })
        .detach();
        cx.observe_global::<ui::Translations>(|this, cx| {
            if this.desktop.read(cx).tray_status() == Status::Ready {
                this.tray(true, cx);
            }
        })
        .detach();
        desktop
    }

    fn tray(&self, enable: bool, cx: &mut Context<Self>) {
        let tray = enable.then(|| {
            let info = &cx.global::<Session>().info;
            Tray::new(&info.id, &info.name, 32, clock_icon())
                .item("show", tr(cx, "timer-open").to_string())
                .item("stop", tr(cx, "timer-stop").to_string())
        });
        self.desktop.update(cx, |d, cx| d.set_tray(tray, cx));
    }

    fn shortcut(&self, enable: bool, cx: &mut Context<Self>) {
        let key = enable
            .then(|| Shortcut::new("show", tr(cx, "timer-open").to_string(), "Ctrl+Shift+F8"));
        self.desktop.update(cx, |d, cx| d.set_shortcuts(key, cx));
    }

    pub(super) fn system_controls(&self, cx: &Context<Self>) -> Div {
        let desktop = self.desktop.read(cx);
        let mut group = ui::column(cx)
            .child(ui::heading(tr(cx, "timer-system"), cx))
            .child(settings::switch_row(
                "timer.notify",
                tr(cx, "timer-notify"),
                cx,
            ));
        for (tray, key, status) in [
            (true, "timer-tray", desktop.tray_status()),
            (false, "timer-shortcut", desktop.shortcut_status()),
        ] {
            let active = matches!(status, Status::Ready | Status::Connecting);
            group = group.child(ui::toggle_row(
                key,
                tr(cx, key),
                active,
                cx.listener(move |this, value: &bool, _, cx| {
                    if tray {
                        this.tray(*value, cx)
                    } else {
                        this.shortcut(*value, cx)
                    }
                }),
                cx,
            ));
            let message = match status {
                Status::Off | Status::Ready => continue,
                Status::Connecting => "timer-connecting",
                Status::Invalid => "timer-invalid",
                Status::Conflict => "timer-conflict",
                Status::Unavailable => "timer-unavailable",
            };
            group = group.child(
                ui::caption(tr(cx, message), cx).when(status != Status::Connecting, |s| {
                    s.text_color(tokens(cx).colors.warning)
                }),
            );
        }
        group
    }
}

// Светлые стрелки на бирюзовом циферблате с прозрачными углами.
fn clock_icon() -> Vec<u8> {
    let mut icon = Vec::with_capacity(32 * 32 * 4);
    for y in -16i32..16 {
        for x in -16i32..16 {
            let color = if x * x + y * y > 225 {
                [0; 4]
            } else if (x.abs() <= 1 && (-10..=1).contains(&y))
                || (y.abs() <= 1 && (0..=7).contains(&x))
            {
                [255; 4]
            } else {
                [0, 98, 92, 255]
            };
            icon.extend_from_slice(&color);
        }
    }
    icon
}
