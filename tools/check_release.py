#!/usr/bin/env python3
"""Проверка движка и двух внешних приложений во временном профиле."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PYTHON = sys.executable
PUBLIC_KEY = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"


def check(tmp, network):
    env = os.environ.copy()
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    env["CARGO_TARGET_DIR"] = str(Path(env.get("CARGO_TARGET_DIR", ROOT / "target")).resolve())
    for name in ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME"):
        folder = tmp / name
        folder.mkdir()
        env[name] = str(folder)

    def run(*cmd, cwd=ROOT):
        print(f"\n[{cwd.name}] {' '.join(map(str, cmd))}", flush=True)
        subprocess.run(cmd, cwd=cwd, env=env, check=True)

    run("cargo", "fmt", "--all", "--", "--check")
    run("cargo", "test", "--locked", "-p", "tn-core")
    run(PYTHON, "tools/check_architecture.py")
    run(PYTHON, "-m", "unittest", "discover", "-s", "tools")
    for flags in ([], ["--all-features"]):
        run("cargo", "clippy", "--locked", "--workspace", "--all-targets", *flags, "--", "-D", "warnings")
        run("cargo", "test", "--locked", "--workspace", *flags)
    run("cargo", "build", "--locked", "--workspace")
    env["RUSTDOCFLAGS"] = env.get("RUSTDOCFLAGS", "") + " -D warnings"
    run("cargo", "doc", "--locked", "--workspace", "--no-deps")
    run("cargo", "doc", "--locked", "--workspace", "--all-features", "--no-deps")
    run("cargo", "build", "--locked", "--workspace", "--all-features", "--release")
    if network:
        run("cargo", "test", "--locked", "-p", "tn-update", "public_github_release", "--", "--ignored")

    for name, options in [
        ("tn-check-basic", []),
        ("tn-check-full", ["--desktop", "--vendor-engine", "--github", "example/notes",
                           "--public-key", PUBLIC_KEY]),
    ]:
        app = tmp / name
        run(PYTHON, ROOT / "tools/new_app.py", app, *options)
        if options:
            app = app.rename(tmp / "relocated")
        run(PYTHON, ROOT / "tools/check_architecture.py", app)
        packages = tomllib.loads((app / "Cargo.lock").read_text(encoding="utf-8"))["package"]
        if sum(p["name"] == "gpui" for p in packages) != 1:
            sys.exit("В приложении ожидается одна версия GPUI")
        run("cargo", "fmt", "--all", "--", "--check", cwd=app)
        run("cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings", cwd=app)
        run("cargo", "test", "--locked", cwd=app)
        run("cargo", "build", "--locked", "--release", cwd=app)
        # Не оставляем в общем target программы с демонстрационными параметрами обновлений.
        for flags in ([], ["--release"]):
            run("cargo", "clean", "--package", name, *flags, cwd=app)
    print("Проверка выпуска завершена")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--network", action="store_true", help="Проверить публичный выпуск GitHub CLI")
    args = parser.parse_args()
    try:
        with tempfile.TemporaryDirectory(prefix="tn-release-") as directory:
            check(Path(directory).resolve(), args.network)
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
