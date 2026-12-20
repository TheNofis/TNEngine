mod app;
mod domain;
mod features;

fn main() -> tnengine::gpui::Result<()> {
    app::run()
}
