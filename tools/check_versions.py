#!/usr/bin/env python3
"""Checks that the version is the same in every file that records it.

The version lives in Cargo.toml, flake.nix, the Scoop manifest, the winget manifests, the
Chocolatey package, and the changelog. A release where these disagree ships the wrong number
somewhere, so this check fails when they don't match.

Usage:
    python tools/check_versions.py            # checks the repository this file lives in
    python tools/check_versions.py --root DIR # checks another folder with the same layout
"""

import argparse
import json
import re
import sys
from pathlib import Path


def first_match(path: Path, pattern: str) -> str | None:
    match = re.search(pattern, path.read_text(encoding="utf-8"), re.MULTILINE)
    return match.group(1) if match else None


def read_versions(root: Path) -> dict[str, str | None]:
    versions: dict[str, str | None] = {}

    versions["Cargo.toml"] = first_match(root / "Cargo.toml", r'^version = "([^"]+)"')
    versions["flake.nix"] = first_match(root / "flake.nix", r'version = "([^"]+)";')

    scoop = root / "packaging" / "scoop" / "debloatx.json"
    versions["packaging/scoop/debloatx.json"] = json.loads(scoop.read_text(encoding="utf-8"))["version"]

    for manifest in sorted((root / "packaging" / "winget").glob("*.yaml")):
        found = first_match(manifest, r"^PackageVersion: (\S+)$")
        if found is not None:
            versions[f"packaging/winget/{manifest.name}"] = found

    versions["packaging/chocolatey/debloatx.nuspec"] = first_match(
        root / "packaging" / "chocolatey" / "debloatx.nuspec", r"<version>([^<]+)</version>"
    )

    versions["CHANGELOG.md (latest release)"] = first_match(
        root / "CHANGELOG.md", r"^## (\d+\.\d+\.\d+)\b"
    )
    return versions


def mismatches(versions: dict[str, str | None]) -> list[str]:
    missing = [name for name, value in versions.items() if value is None]
    problems = [f"{name} has no version" for name in missing]
    found = {value for value in versions.values() if value is not None}
    if len(found) > 1:
        listing = ", ".join(f"{name} says {value}" for name, value in versions.items() if value)
        problems.append(f"the versions disagree: {listing}")
    return problems


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args(argv)

    versions = read_versions(args.root)
    problems = mismatches(versions)
    if problems:
        for problem in problems:
            print(f"error: {problem}")
        return 1
    print(f"ok: every file says {next(iter(versions.values()))}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
