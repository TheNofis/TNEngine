"""Отрицательные сценарии для проверок границ и переводов."""
from pathlib import Path
import tempfile
import unittest

from check_architecture import graph_errors, package_errors


class ArchitectureTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / "notes"
        (self.root / "src/domain").mkdir(parents=True)
        (self.root / "locales").mkdir()
        for lang in ["ru", "en"]:
            (self.root / f"locales/{lang}.ftl").write_text("app-total = { $count }", encoding="utf-8")

    def errors(self):
        return list(package_errors(self.root, {"tn-settings"}))

    def test_graph_finds_transitive_gui(self):
        names = ["tn-core", "other", "gpui"]
        data = {
            "packages": [{"name": n, "id": i} for i, n in enumerate(names)],
            "resolve": {"nodes": [
                {"id": 0, "dependencies": [1]},
                {"id": 1, "dependencies": [2]},
                {"id": 2, "dependencies": []},
            ]},
        }
        self.assertIn("gpui", next(graph_errors(data)))

    def test_nested_core_and_domain(self):
        path = self.root / "src/domain/mod.rs"
        path.write_text('// gpui::App\n/* tnengine */ const A: &str = "gpui";')
        self.assertEqual(self.errors(), [])
        path.write_text("fn bad() { crate::app::run(); }")
        self.assertIn("crate::app", self.errors()[0])
        self.root = self.root.rename(self.root.with_name("tn-core"))
        (self.root / "src/nested").mkdir()
        (self.root / "src/nested/example.rs").write_text("use gpui::App;")
        self.assertTrue(any("example.rs" in error for error in self.errors()))

    def test_io_and_missing_key_in_both_languages(self):
        (self.root / "src/view.rs").write_text(
            'fn render() { if true {} std::fs::metadata("a"); '
            'tr(cx, "tn-settings"); tr(cx, "app-clear"); }'
        )
        errors = self.errors()
        self.assertEqual(len(errors), 2)
        self.assertIn("render", errors[0])
        self.assertIn("app-clear", errors[1])

    def test_variable_mismatch_and_dynamic_key(self):
        (self.root / "locales/en.ftl").write_text("app-total = { $amount }")
        (self.root / "locales/required.txt").write_text("app-dynamic")
        self.assertEqual(len(self.errors()), 2)


if __name__ == "__main__":
    unittest.main()
