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
        for (n, ru, en) in [
            (0, "элементов", "items"),
            (1, "элемент", "item"),
            (2, "элемента", "items"),
            (5, "элементов", "items"),
            (11, "элементов", "items"),
            (21, "элемент", "items"),
            (24, "элемента", "items"),
        ] {
            let mut args = FluentArgs::new();
            args.set("count", n);
            let unit = if lang == "ru" { ru } else { en };
            assert_eq!(catalog.format("app-unit", Some(&args)), unit);
            let total = catalog.format("app-total", Some(&args));
            assert!(total.contains(&n.to_string()) && total.contains(unit));
            let undo = catalog.format("app-restore-count", Some(&args));
            assert!(undo.contains(&catalog.text("app-restore")) && undo.contains(&total));
        }
        let add = if lang == "ru" {
            "Добавить"
        } else {
            "Add"
        };
        for step in [1, 5] {
            let mut args = FluentArgs::new();
            args.set("step", step);
            let label = catalog.format("app-increment", Some(&args));
            assert!(label.contains(add) && label.contains(&step.to_string()));
        }
    }
}
