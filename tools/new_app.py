#!/usr/bin/env python3
"""Создаёт независимый проект на TNEngine с одним локальным путём к движку."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--name", help="Имя пакета Cargo, по умолчанию имя каталога")
    parser.add_argument("--id", help="Постоянный идентификатор приложения")
    parser.add_argument("--desktop", action="store_true", help="Добавить системные функции и настройку автозапуска")
    parser.add_argument("--github", metavar="OWNER/REPO", help="Публичный репозиторий выпусков приложения")
    parser.add_argument("--public-key", metavar="HEX", help="Открытый ключ Ed25519 из tn-release")
    parser.add_argument("--vendor-engine", action="store_true", help="Включить в проект отдельную копию исходников движка")
    args = parser.parse_args()
    destination = args.destination.expanduser().absolute()
    destination = destination.parent.resolve() / destination.name
    if any(destination.is_relative_to(ROOT / folder) for folder in ("crates", "templates/starter")):
        parser.error("Нельзя создавать приложение внутри копируемых исходников")
    name = args.name or destination.name
    reserved = {"build", "deps", "examples", "test", "tnengine", "tn-core", "tn-shell", "tn-ui", "tn-update"}
    if not re.fullmatch(r"[a-z][a-z0-9_-]*", name) or name in reserved:
        parser.error("Укажите --name с именем Cargo в нижнем регистре, например notes-app")
    app_id = args.id or f"com.thenofis.{name}"
    if len(app_id) > 200 or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*(?:[.][A-Za-z0-9][A-Za-z0-9_-]*)*", app_id):
        parser.error("Некорректный --id")
    features = ["desktop"] if args.desktop else []
    if args.github is not None or args.public_key is not None:
        if not (args.github and args.public_key):
            parser.error("Параметры --github и --public-key нужны вместе")
        if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9_.-]{1,100}", args.github) or args.github.endswith(("/.", "/..")):
            parser.error("Укажите --github в формате OWNER/REPO")
        if not re.fullmatch(r"[a-fA-F0-9]{64}", args.public_key) or args.public_key == "0" * 64:
            parser.error("Ожидается открытый ключ из tn-release в виде 64 шестнадцатеричных цифр")
        features.append("updates")
    if destination.exists() or destination.is_symlink():
        parser.error("Каталог уже существует. Выберите новый путь")
    try:
        # Временный каталог находится на том же диске и на той же глубине.
        destination.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=destination.parent, prefix=".tn-new-") as tmp:
            stage = Path(tmp)
            prepare(stage, name, app_id, features, args)
            subprocess.run(["cargo", "tree", "--depth", "0"], cwd=stage,
                           stdout=subprocess.DEVNULL, check=True)
            if destination.exists() or destination.is_symlink():
                raise FileExistsError(destination)
            stage.rename(destination)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(f"Не удалось создать проект {destination} — {error}")
    print(destination)


def replace_once(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"Изменилась структура шаблона, ожидается {before!r}")
    return text.replace(before, after, 1)


def vendor_engine(stage, manifest):
    target = stage / "vendor" / "tnengine"
    target.mkdir(parents=True)
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    text, count = re.subn(r"^members\s*=.*$", 'members = ["crates/*"]', text, flags=re.MULTILINE)
    if count != 1:
        raise ValueError("Ожидается список пакетов движка")
    (target / "Cargo.toml").write_text(text, encoding="utf-8")
    for package, dependency in manifest["workspace"]["dependencies"].items():
        if isinstance(dependency, dict) and dependency.get("path") == f"crates/{package}":
            source = ROOT / dependency["path"]
            files = [source / "Cargo.toml", *source.glob("build.rs"),
                     *source.glob("src/**/*.rs"), *source.glob("locales/*.ftl"), *source.glob("locales/required.txt")]
            for file in files:
                dest = target / file.relative_to(ROOT)
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(file, dest)
    return "vendor/tnengine/crates/tnengine"


def prepare(stage, name, app_id, features, args):
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    gpui = manifest["workspace"]["dependencies"]["gpui"]
    version = manifest["workspace"]["package"]["version"]
    if args.vendor_engine:
        engine = vendor_engine(stage, manifest)
    else:
        try:
            engine = os.path.relpath(ROOT / "crates/tnengine", stage)
        except ValueError:  # Разные диски Windows
            engine = str(ROOT / "crates/tnengine")
    template = ROOT / "templates/starter"
    shutil.copytree(template, stage, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns("target", "Cargo.lock", ".git"))
    for rel in ["Cargo.toml", "README.md", "src/app/mod.rs", "src/app/release.rs"]:
        file = stage / rel
        text = file.read_text(encoding="utf-8")
        if rel == "Cargo.toml":
            text = replace_once(text, "default = []", f"default = {json.dumps(features)}")
            text = replace_once(text, '"tn-starter"', json.dumps(name))
            text = replace_once(text, "gpui.workspace = true", f"gpui = {json.dumps(gpui)}")
            text = replace_once(text, "tnengine.workspace = true",
                                f'tnengine = {{ path = {json.dumps(engine, ensure_ascii=False)}, version = "={version}" }}')
            text += '\n[workspace]\nresolver = "3"\n'
            if args.vendor_engine:
                text += 'exclude = ["vendor/tnengine"]\n'
            text += '\n[profile.dev]\ndebug = 0\nincremental = false\n'
        if rel == "README.md":
            text = replace_once(text, "# tn-starter", f"# {name}")
        if rel in ("README.md", "src/app/mod.rs"):
            text = replace_once(text, "com.thenofis.tn-starter", app_id)
        if rel == "src/app/release.rs" and args.github:
            text = replace_once(text, 'REPOSITORY: &str = ""', f'REPOSITORY: &str = "{args.github}"')
            text = replace_once(text, 'PUBLIC_KEY: &str = ""', f'PUBLIC_KEY: &str = "{args.public_key}"')
        file.write_text(text, encoding="utf-8")
    for rel in ["rust-toolchain.toml", "rustfmt.toml", ".gitignore", "Cargo.lock"]:
        shutil.copyfile(ROOT / rel, stage / rel)
    for folder in ["assets", "src/infrastructure", "src/shared"]:
        (stage / folder).mkdir(exist_ok=True)


if __name__ == "__main__":
    main()
