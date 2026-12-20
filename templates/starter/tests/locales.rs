use tnengine::core::i18n::{Catalog, FluentArgs};

#[test]
fn translations_match() {
    let mut catalog = Catalog::new(&[
        ("en", include_str!("../locales/en.ftl")),
        ("ru", include_str!("../locales/ru.ftl")),
    ])
    .unwrap();
    for lang in ["en", "ru"] {
        assert!(catalog.missing(lang).is_empty());
        catalog.select(Some(lang));
        let mut args = FluentArgs::new();
        args.set("count", 2);
        let text = catalog.format("app-total", Some(&args));
        assert!(text.contains(if lang == "ru" {
            "элемента"
        } else {
            "items"
        }));
    }
}
