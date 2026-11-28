#!/usr/bin/env python3
"""Checks a debloatx .reg patch file on its own, without the Rust code.

It reads the file the way regedit does (UTF-16LE with a byte order mark) and checks:

* the header line and CRLF line endings
* every line is a blank, a comment, a section header, or a value debloatx writes
* section roots are HKEY_CURRENT_USER or HKEY_LOCAL_MACHINE
* DWORD values have eight hex digits, and deletions use the "-" form

With --catalog, every value is also checked against site/data/catalog.json, so a patch can't
set a value the catalog doesn't know about. With --preset, the patch must set every tweak in
that preset.

Usage:
    python tools/check_patch.py patches/safe.reg --catalog site/data/catalog.json --preset safe

Exit status is 0 when the file passes and 1 when it doesn't.
"""

import argparse
import json
import re
import sys
from pathlib import Path

HEADER = "Windows Registry Editor Version 5.00"
ROOTS = {"HKEY_CURRENT_USER", "HKEY_LOCAL_MACHINE"}
HIVE_ROOTS = {"CurrentUser": "HKEY_CURRENT_USER", "LocalMachine": "HKEY_LOCAL_MACHINE"}

SECTION = re.compile(r"^\[(?P<root>[A-Z_]+)\\(?P<key>.+)\]$")
DWORD = re.compile(r'^"(?P<name>(?:[^"\\]|\\.)*)"=dword:(?P<value>[0-9a-f]{8})$')
DELETE = re.compile(r'^"(?P<name>(?:[^"\\]|\\.)*)"=-$')


def read_text(path: Path) -> str:
    data = path.read_bytes()
    if data[:2] == b"\xff\xfe":
        return data[2:].decode("utf-16-le")
    raise ValueError("the file has no UTF-16LE byte order mark, so regedit may refuse it")


def unescape(name: str) -> str:
    return re.sub(r"\\(.)", r"\1", name)


def check_text(text: str):
    """Returns (errors, dwords). dwords is a list of (root, key, name, value) tuples."""
    errors = []
    dwords = []

    if "\n" in text.replace("\r\n", ""):
        errors.append("the file has bare LF line endings, regedit expects CRLF")
    lines = text.split("\r\n")
    if lines and lines[-1] == "":
        lines = lines[:-1]

    if not lines or lines[0] != HEADER:
        errors.append(f"the first line must be '{HEADER}'")
        return errors, dwords

    root = key = None
    for number, line in enumerate(lines[1:], start=2):
        if line == "" or line.startswith(";"):
            continue
        section = SECTION.match(line)
        if section:
            if section["root"] not in ROOTS:
                errors.append(f"line {number}: unknown root {section['root']}")
            root, key = section["root"], section["key"]
            continue
        value = DWORD.match(line)
        if value:
            if root is None:
                errors.append(f"line {number}: a value appears before any section")
                continue
            dwords.append((root, key, unescape(value["name"]), int(value["value"], 16)))
            continue
        if DELETE.match(line):
            if root is None:
                errors.append(f"line {number}: a deletion appears before any section")
            continue
        errors.append(f"line {number}: not a line debloatx writes: {line!r}")

    return errors, dwords


def check_catalog(dwords, catalog, preset):
    """Returns a list of problems that compare the patch with the catalog."""
    problems = []
    dword_tweaks = [t for t in catalog if t["action"]["type"] == "dword"]
    known = {}
    for tweak in dword_tweaks:
        action = tweak["action"]
        root = HIVE_ROOTS[action["hive"]]
        known[(root, action["key"], action["name"], action["value"])] = tweak["id"]

    seen = set()
    for root, key, name, value in dwords:
        match = known.get((root, key, name, value))
        if match is None:
            problems.append(f"{root}\\{key} \"{name}\" = {value} is not in the catalog")
        else:
            seen.add(match)

    if preset:
        for tweak in catalog:
            if preset == "safe" and tweak["level"] != "safe":
                continue
            if tweak["action"]["type"] == "dword" and tweak["id"] not in seen:
                problems.append(f"the {preset} preset should set {tweak['id']}, but the patch doesn't")
    return problems


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("patch", type=Path, help="the .reg file to check")
    parser.add_argument("--catalog", type=Path, help="site/data/catalog.json, to compare values")
    parser.add_argument("--preset", choices=["safe", "all"], help="require every tweak in this preset")
    args = parser.parse_args(argv)

    try:
        text = read_text(args.patch)
    except (OSError, ValueError) as err:
        print(f"error: {err}")
        return 1

    errors, dwords = check_text(text)
    if args.catalog:
        catalog = json.loads(args.catalog.read_text(encoding="utf-8"))
        errors += check_catalog(dwords, catalog, args.preset)

    if errors:
        for error in errors:
            print(f"error: {error}")
        print(f"{len(errors)} problem(s) in {args.patch}")
        return 1

    print(f"ok: {args.patch} has {len(dwords)} value(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
