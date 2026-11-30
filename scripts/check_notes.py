#!/usr/bin/env python3
"""Validate chapter structure, relative images, and standalone Rust examples."""
import argparse
import pathlib
import re
import shutil
import subprocess
import tempfile
import os

ROOT = pathlib.Path(__file__).resolve().parents[1]
EXPECTED = [3, 3, 5, 3, 3, 3, 5, 3, 3, 3, 3, 6, 4, 5, 6, 4, 6, 3, 3, 5, 3]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--structure-only", action="store_true")
    args = parser.parse_args()
    paths = [ROOT / "chapters" / f"chapter-{n:02}.md" for n in range(1, 22)]
    paths.append(ROOT / "chapters" / "appendix.md")
    paths.extend(ROOT / "chapters" / f"bonus-{n:02}.md" for n in range(1, 12))
    failures, examples = [], []
    for i, path in enumerate(paths):
        if not path.is_file():
            failures.append(f"Missing: {path}")
            continue
        text = path.read_text(encoding="utf-8")
        if i < 21:
            headings = re.findall(r"^## (\d+\.\d+) ", text, re.M)
            expected = [f"{i+1}.{j}" for j in range(1, EXPECTED[i]+1)]
            if headings != expected:
                failures.append(f"{path.name}: wrong section headings {headings}")
            if "## Exam practice and answers" not in text:
                failures.append(f"{path.name}: missing practice")
        if path.name.startswith("bonus-"):
            for required in (
                "## Exam practice and answers",
                "## Why this material disappeared from the latest edition",
                "**Which edition removed it?**",
                "**Why was it removed?**",
                "**What replaced it?**",
                "**Sources:**",
            ):
                if required not in text:
                    failures.append(f"{path.name}: missing {required}")
        for img in re.findall(r"!\[[^\]]*\]\(([^)]+)\)", text):
            if not (path.parent / img).is_file():
                failures.append(f"{path.name}: broken image {img}")
        for n, code in enumerate(re.findall(r"^\x60\x60\x60rust[ \t]*\n(.*?)^\x60\x60\x60[ \t]*$", text, re.M | re.S), 1):
            examples.append((f"{path.stem}-{n}", code))
    if not args.structure_only:
        if not shutil.which("rustc"):
            failures.append("rustc missing; install stable or use --structure-only")
        else:
            with tempfile.TemporaryDirectory() as temp:
                temp = pathlib.Path(temp)
                for name, code in examples:
                    src = temp / (name + ".rs")
                    exe = temp / ("example.exe" if os.name == "nt" else "example")
                    src.write_text(code, encoding="utf-8")
                    try:
                        subprocess.run(["rustc", "--edition", "2024", "--crate-name", "example", str(src), "-o", str(exe)], check=True, capture_output=True, text=True, timeout=60)
                        subprocess.run([str(exe)], check=True, capture_output=True, text=True, timeout=15)
                    except (subprocess.CalledProcessError, subprocess.TimeoutExpired) as exc:
                        failures.append(f"{name}: {exc}\n{exc.stderr or ''}")
    print(f"Checked {len(paths)} expected files; {len(examples)} standalone examples identified.")
    if args.structure_only:
        print("Compilation and execution skipped (--structure-only).")
    for failure in failures:
        print("FAIL:", failure)
    print("PASS" if not failures else f"FAIL: {len(failures)} issue(s)")
    return int(bool(failures))

if __name__ == "__main__":
    raise SystemExit(main())
