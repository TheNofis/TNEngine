"""Проверки генератора без запуска графики и без реальных настроек."""
from pathlib import Path
import os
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

    def generate(self, *args, env=None):
        return subprocess.run(
            [sys.executable, GENERATOR, self.app, *args],
            text=True, capture_output=True, env=env,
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

    def test_cargo_failure_leaves_destination_available(self):
        env = dict(os.environ, CARGO_HOME=str(self.app.parent / "empty-cargo"),
                   CARGO_NET_OFFLINE="true")
        result = self.generate(env=env)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Traceback", result.stderr)
        self.assertFalse(self.app.exists())
        self.assertFalse(list(self.app.parent.glob(".tn-new-*")))
        self.assertEqual(self.generate().returncode, 0)

    def test_symlink_parent_and_existing_link(self):
        parent = self.app.parent / "nested" / "real"
        parent.mkdir(parents=True)
        link = self.app.parent / "via"
        try:
            link.symlink_to(parent, target_is_directory=True)
        except OSError as error:
            self.skipTest(str(error))
        self.app = link / "notes"
        result = self.generate()
        self.assertEqual(result.returncode, 0, result.stderr)
        dep = tomllib.loads((self.app / "Cargo.toml").read_text())["dependencies"]["tnengine"]
        self.assertEqual((self.app.resolve() / dep["path"]).resolve(),
                         GENERATOR.resolve().parents[1] / "crates/tnengine")
        self.app = link / "dangling"
        self.app.symlink_to(parent / "absent", target_is_directory=True)
        self.assertNotEqual(self.generate().returncode, 0)
        self.assertTrue(self.app.is_symlink())
        self.assertFalse((parent / "absent").exists())

    def test_vendor_snapshot_uses_engine_versions(self):
        result = self.generate("--vendor-engine")
        self.assertEqual(result.returncode, 0, result.stderr)
        root = GENERATOR.resolve().parents[1]
        workspace = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]
        deps = tomllib.loads((self.app / "Cargo.toml").read_text())["dependencies"]
        self.assertEqual(deps["gpui"], workspace["dependencies"]["gpui"])
        self.assertEqual(deps["tnengine"]["version"], "=" + workspace["package"]["version"])
        engine = (self.app / deps["tnengine"]["path"]).resolve()
        self.assertTrue(engine.is_relative_to(self.app.resolve()))
        self.assertTrue((engine / "src/lib.rs").is_file())
        self.assertEqual((engine / "src/lib.rs").read_bytes(),
                         (root / "crates/tnengine/src/lib.rs").read_bytes())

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
