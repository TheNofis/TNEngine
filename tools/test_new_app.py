"""Проверки генератора без запуска графики и без реальных настроек."""
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import unittest

GENERATOR = Path(__file__).with_name("new_app.py")
PUBLIC_KEY = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"


class GeneratorTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.app = Path(temp.name) / "notes"

    def generate(self, *args):
        return subprocess.run(
            [sys.executable, GENERATOR, self.app, *args],
            text=True, capture_output=True,
        )

    def test_features_are_opt_in(self):
        self.assertEqual(self.generate().returncode, 0)
        manifest = tomllib.loads((self.app / "Cargo.toml").read_text())
        self.assertEqual(manifest["features"]["default"], [])
        self.assertTrue((self.app / "Cargo.lock").exists())
        self.assertNotEqual(self.generate("--desktop").returncode, 0)

    def test_application_owns_its_release_identity(self):
        result = self.generate(
            "--desktop", "--id", "org.example.notes",
            "--github", "example/notes", "--public-key", PUBLIC_KEY,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest = tomllib.loads((self.app / "Cargo.toml").read_text())
        self.assertEqual(manifest["features"]["default"], ["desktop", "updates"])
        app = self.app / "src/app"
        self.assertIn('id("org.example.notes")', (app / "mod.rs").read_text())
        release = (app / "release.rs").read_text()
        self.assertIn('"example/notes"', release)
        self.assertIn(PUBLIC_KEY, release)
        self.assertNotIn("com.thenofis.tn-starter", (self.app / "README.md").read_text())

    def test_invalid_options_leave_no_project(self):
        for options in [
            ("--github", "example/notes"),
            ("--public-key", PUBLIC_KEY),
            ("--github", "example/notes", "--public-key", "00" * 32),
            ("--github", "example/..", "--public-key", PUBLIC_KEY),
            ("--github", "example/notes", "--public-key", "issuer.key"),
            ("--name", "tn-update"),
        ]:
            with self.subTest(options=options):
                self.assertEqual(self.generate(*options).returncode, 2)
                self.assertFalse(self.app.exists())


if __name__ == "__main__":
    unittest.main()
