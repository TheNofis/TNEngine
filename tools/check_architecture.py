#!/usr/bin/env python3
"""Проверяет зависимости, границы модулей и локализацию движка или приложения."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
LAYERS = {
    "tn-core": set(),
    "tn-update": set(),
    "tn-ui": {"tn-core"},
    "tn-shell": {"tn-core", "tn-ui", "tn-update"},
    "tnengine": {"tn-core", "tn-ui", "tn-shell"},
}


def graph_errors(metadata):
    names = {p["id"]: p["name"] for p in metadata["packages"]}
    edges = {node["id"]: set(node["dependencies"]) for node in metadata["resolve"]["nodes"]}
    for node, name in names.items():
        if name not in LAYERS:
            continue
        direct = {names[dep] for dep in edges[node]}
        for dep in (direct & LAYERS.keys()) - LAYERS[name]:
            yield f"{name} → {dep} нарушает направление зависимостей"
        if name not in ("tn-core", "tn-update"):
            continue
        pending, seen = [node], set()
        while pending:
            current = pending.pop()
            if current in seen:
                continue
            seen.add(current)
            dep = names[current]
            if dep.startswith("gpui") or dep in ("tnengine", "tn-ui", "tn-shell"):
                yield f"{name} зависит от графического пакета {dep}"
            pending.extend(edges[current] - seen)


def metadata(root):
    version = subprocess.check_output(["rustc", "-vV"], text=True, cwd=root)
    host = re.search(r"^host: (.+)$", version, re.MULTILINE).group(1)
    return json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--all-features", "--filter-platform", host,
    ], cwd=root))


# Эвристики исходников дополняют проверку графа. Сохраняем позиции строк.
TOKENS = re.compile(
    r'//[^\n]*|/\*.*?\*/|(?:b?r)(?P<hash>\#*)".*?"(?P=hash)|'
    r'b?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'',
    re.DOTALL,
)
IO = re.compile(r"\b(?:fs|File|OpenOptions|TcpStream|UdpSocket|Command|reqwest)\s*::")
TRANSLATION = re.compile(
    r'(?:\b(?:tr|tr_args)\s*\(\s*[^,()]+,|\b(?:catalog|translations)\.(?:text|format)\s*\()'
    r'\s*"([a-zA-Z][\w-]*)"'
)


def source_errors(path, root, keys):
    text = path.read_text(encoding="utf-8")
    relative = path.relative_to(root / "src")
    layer = relative.parts[0].removesuffix(".rs")
    code = list(text)
    literals = set()
    for token in TOKENS.finditer(text):
        if token[0].startswith('"'):
            literals.add(token.end())
        code[token.start():token.end()] = re.sub(r"[^\n]", " ", token[0])
    code = "".join(code)

    def issue(index, message):
        line = text.count("\n", 0, index) + 1
        return f"{path}:{line} — {message}"

    if root.name in ("tn-core", "tn-update") or layer == "domain":
        pattern = r"\b(?:gpui\w*|tn_ui|tn_shell|tnengine)\b"
        if layer == "domain":
            pattern += r"|\b(?:tn_core|tn_update)\b|\b(?:super|crate)::(?:app|features|infrastructure)\b"
        for match in re.finditer(pattern, code):
            yield issue(match.start(), f"недопустимая зависимость {match[0]}")

    def bodies(pattern):
        for start in re.finditer(pattern, code):
            depth = 1
            for brace in re.finditer(r"[{}]", code[start.end():]):
                depth += 1 if brace[0] == "{" else -1
                if depth == 0:
                    yield start.end(), start.end() + brace.start()
                    break

    for start, end in bodies(r"\bfn\s+render\b[^;{]*\{"):
        for match in IO.finditer(code, start, end):
            yield issue(match.start(), "ввод-вывод в render")
    tests = list(bodies(r"#\[cfg\(test\)\]\s*mod\s+\w+\s*\{"))
    for match in TRANSLATION.finditer(text):
        if any(start <= match.start() < end for start, end in tests):
            continue
        if match.end() in literals and code[match.start()].isalpha() and match[1] not in keys:
            yield issue(match.start(), f"нет перевода {match[1]}")


def messages(path):
    # Синтаксис и дубли ключей проверяются через Fluent в тестах приложения.
    result = {}
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line and not line[0].isspace():
            match = re.match(r"^([a-zA-Z][\w-]*)\s*=", line)
            current = match[1] if match else None
            if current:
                result[current] = set()
        if current:
            result[current].update(re.findall(r"\$([a-zA-Z][\w-]*)", line))
    return result


def package_errors(root, builtin):
    keys = set(builtin)
    locales = root / "locales"
    if locales.is_dir():
        en, ru = [messages(locales / f"{lang}.ftl") for lang in ("en", "ru")]
        for key in sorted(en.keys() | ru.keys()):
            if en.get(key) != ru.get(key):
                yield f"{locales} — разные ключи или аргументы Fluent для {key}"
        keys.update(en.keys() & ru.keys())
        required = locales / "required.txt"
        if required.exists():
            for line in required.read_text(encoding="utf-8").splitlines():
                key = line.partition("#")[0].strip()
                if key and key not in keys:
                    yield f"{required} — нет обязательного перевода {key}"
    for path in sorted((root / "src").rglob("*.rs")):
        yield from source_errors(path, root, keys)


def check(root):
    if not (root / "Cargo.toml").is_file():
        raise ValueError(f"Манифест не найден в {root}")
    graph = metadata(root)
    yield from graph_errors(graph)
    packages = {p["id"]: Path(p["manifest_path"]).parent for p in graph["packages"]}
    core = next((packages[p["id"]] for p in graph["packages"] if p["name"] == "tn-core"), None)
    if core is None:
        raise ValueError(f"В графе {root} нет tn-core")
    builtin = messages(core / "locales/en.ftl").keys() & messages(core / "locales/ru.ftl").keys()
    for member in graph["workspace_members"]:
        yield from package_errors(packages[member], builtin)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", nargs="?", type=Path, default=ROOT)
    try:
        problems = list(check(parser.parse_args().project.resolve()))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"Проверка не завершена — {error}")
    if problems:
        sys.exit("\n".join(problems))
    print("Проверки архитектуры и переводов пройдены")
