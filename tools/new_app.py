#!/usr/bin/env python3
"""Создаёт независимый проект на TNEngine с одним локальным путём к движку."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--name", help="Имя пакета Cargo, по умолчанию имя каталога")
    parser.add_argument("--id", help="Постоянный идентификатор приложения")
    args = parser.parse_args()
    destination = args.destination.expanduser().absolute()
    name = args.name or destination.name
    reserved = {"build", "deps", "examples", "test", "tnengine", "tn-core", "tn-shell", "tn-ui"}
    if not re.fullmatch(r"[a-z][a-z0-9_-]*", name) or name in reserved:
        parser.error("Укажите --name с именем Cargo в нижнем регистре, например notes-app")
    app_id = args.id or f"com.thenofis.{name}"
    if len(app_id) > 200 or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*(?:[.][A-Za-z0-9][A-Za-z0-9_-]*)*", app_id):
        parser.error("Некорректный --id")
    if destination.exists() or destination.is_symlink():
        parser.error("Каталог уже существует. Выберите новый путь")
    try:
        engine = os.path.relpath(ROOT / "crates/tnengine", destination)
    except ValueError:  # Разные диски Windows
        engine = str(ROOT / "crates/tnengine")
    template = ROOT / "templates/starter"
    shutil.copytree(template, destination, ignore=shutil.ignore_patterns("target", "Cargo.lock", ".git"))
    for rel in ["Cargo.toml", "README.md", "src/app/mod.rs"]:
        file = destination / rel
        text = file.read_text(encoding="utf-8").replace("com.thenofis.tn-starter", app_id)
        if rel == "Cargo.toml":
            text = text.replace('"tn-starter"', f'"{name}"').replace('"../../crates/tnengine"', json.dumps(engine, ensure_ascii=False))
            text += "\n[workspace]\nresolver = \"3\"\n\n[profile.dev]\ndebug = 0\nincremental = false\n"
        if rel == "README.md":
            text = text.replace("tn-starter", name)
        file.write_text(text, encoding="utf-8")
    for rel in ["rust-toolchain.toml", "rustfmt.toml", ".gitignore", "Cargo.lock"]:
        shutil.copyfile(ROOT / rel, destination / rel)
    for folder in ["assets", "src/infrastructure", "src/shared"]:
        (destination / folder).mkdir(exist_ok=True)
    # Cargo оставит в lock-файле только граф зависимостей этого приложения.
    subprocess.run(
        ["cargo", "tree", "--depth", "0"], cwd=destination,
        stdout=subprocess.DEVNULL, check=True,
    )
    print(destination)


if __name__ == "__main__":
    main()
