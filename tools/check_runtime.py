#!/usr/bin/env python3
"""Запуск релизных окон в Linux с временным профилем и замером памяти в простое."""
import argparse
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def measure(executable, seconds):
    with tempfile.TemporaryDirectory(prefix="tn-runtime-") as tmp:
        env = os.environ.copy()
        for key in ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME"):
            folder = Path(tmp) / key
            folder.mkdir()
            env[key] = str(folder)
        with subprocess.Popen([executable], env=env) as process:
            try:
                rollup = Path("/proc") / str(process.pid) / "smaps_rollup"
                samples = []
                for _ in range(seconds):
                    time.sleep(1)
                    if process.poll() is not None:
                        sys.exit(f"{executable.name} завершился до конца замера с кодом {process.returncode}")
                    memory = {line.split(":")[0]: int(line.split()[1]) / 1024
                              for line in rollup.read_text().splitlines() if line.startswith(("Rss:", "Pss:"))}
                    samples.append(memory)
                pss = [s["Pss"] for s in samples]
                rss = [s["Rss"] for s in samples]
                print(f"{executable.name}, {seconds} с, медиана RSS {statistics.median(rss):.1f} МиБ, "
                      f"медиана PSS {statistics.median(pss):.1f} МиБ, "
                      f"PSS от первого до последнего замера {pss[0]:.1f} → {pss[-1]:.1f} МиБ", flush=True)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seconds", type=int, default=15, help="Длительность на одно окно")
    args = parser.parse_args()
    if args.seconds < 1:
        parser.error("Нужно хотя бы одно измерение")
    if sys.platform != "linux" or not (os.environ.get("WAYLAND_DISPLAY") or os.environ.get("DISPLAY")):
        parser.error("Нужна графическая сессия Linux")
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    for package in ("tn-minimal", "tn-gallery"):
        subprocess.run(["cargo", "build", "--release", "--locked", "-p", package,
                        "--target-dir", target], check=True, cwd=ROOT)
        measure(target / "release" / package, args.seconds)
