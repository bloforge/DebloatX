#!/usr/bin/env python3
"""Prints the changelog section for one version, for the GitHub release notes.

    python tools/release_notes.py 0.1.0 --out dist/RELEASE_NOTES.md

The file is always written as UTF-8, whatever the console encoding is.

The section starts at "## 0.1.0" and ends at the next "## " heading. Exits 1 when the version
isn't in the changelog, so a release can't go out with empty notes.
"""

import argparse
import sys
from pathlib import Path


def section(changelog: str, version: str) -> str | None:
    lines = changelog.splitlines()
    start = None
    for number, line in enumerate(lines):
        if line.startswith("## ") and line[3:].split(" ")[0] == version:
            start = number + 1
            break
    if start is None:
        return None

    body = []
    for line in lines[start:]:
        if line.startswith("## "):
            break
        body.append(line)
    return "\n".join(body).strip() + "\n"


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("version", help="the version to print, such as 0.1.0")
    parser.add_argument(
        "--changelog",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "CHANGELOG.md",
    )
    parser.add_argument("--out", type=Path, help="write the notes to this file instead of the screen")
    args = parser.parse_args(argv)

    text = section(args.changelog.read_text(encoding="utf-8"), args.version)
    if text is None or not text.strip():
        print(f"error: {args.version} has no section in {args.changelog}", file=sys.stderr)
        return 1
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.buffer.write(text.encode("utf-8"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
