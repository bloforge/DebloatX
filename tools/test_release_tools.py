"""Tests for tools/check_versions.py and tools/release_notes.py.
Run with: python -m unittest discover -s tools"""

import tempfile
import unittest
from pathlib import Path

import check_versions
import release_notes

ROOT = Path(__file__).resolve().parent.parent

CHANGELOG = """# Changelog

## Unreleased

- something new

## 0.2.0 - 2026-12-01

- the second release

## 0.1.0 - 2026-11-28

First release.

- a thing
"""


def make_tree(root: Path, cargo: str = "0.1.0", chocolatey: str = "0.1.0") -> None:
    (root / "packaging" / "scoop").mkdir(parents=True)
    (root / "packaging" / "winget").mkdir(parents=True)
    (root / "packaging" / "chocolatey").mkdir(parents=True)
    (root / "Cargo.toml").write_text(f'[package]\nname = "debloatx"\nversion = "{cargo}"\n', encoding="utf-8")
    (root / "flake.nix").write_text('  version = "0.1.0";\n', encoding="utf-8")
    (root / "packaging" / "scoop" / "debloatx.json").write_text('{"version": "0.1.0"}', encoding="utf-8")
    (root / "packaging" / "winget" / "bloforge.debloatx.yaml").write_text(
        "PackageIdentifier: bloforge.debloatx\nPackageVersion: 0.1.0\n", encoding="utf-8"
    )
    (root / "packaging" / "chocolatey" / "debloatx.nuspec").write_text(
        f"<package><metadata><version>{chocolatey}</version></metadata></package>\n", encoding="utf-8"
    )
    (root / "CHANGELOG.md").write_text("# Changelog\n\n## 0.1.0 - 2026-11-28\n\n- x\n", encoding="utf-8")


class CheckVersionsTests(unittest.TestCase):
    def test_the_repository_agrees_with_itself(self):
        self.assertEqual(check_versions.mismatches(check_versions.read_versions(ROOT)), [])

    def test_matching_files_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_tree(root)
            self.assertEqual(check_versions.mismatches(check_versions.read_versions(root)), [])

    def test_a_stale_chocolatey_version_is_reported(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_tree(root, chocolatey="0.0.9")
            problems = check_versions.mismatches(check_versions.read_versions(root))
            self.assertTrue(any("disagree" in p for p in problems))

    def test_a_missing_version_is_reported(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_tree(root)
            (root / "flake.nix").write_text("no version here\n", encoding="utf-8")
            problems = check_versions.mismatches(check_versions.read_versions(root))
            self.assertTrue(any("flake.nix has no version" in p for p in problems))


class ReleaseNotesTests(unittest.TestCase):
    def test_prints_only_the_requested_section(self):
        text = release_notes.section(CHANGELOG, "0.1.0")
        self.assertIn("First release.", text)
        self.assertIn("a thing", text)
        self.assertNotIn("second release", text)
        self.assertNotIn("something new", text)

    def test_the_middle_section_stops_at_the_next_heading(self):
        text = release_notes.section(CHANGELOG, "0.2.0")
        self.assertIn("the second release", text)
        self.assertNotIn("First release.", text)

    def test_an_unknown_version_gives_nothing(self):
        self.assertIsNone(release_notes.section(CHANGELOG, "9.9.9"))

    def test_the_command_fails_for_an_unknown_version(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "CHANGELOG.md"
            path.write_text(CHANGELOG, encoding="utf-8")
            self.assertEqual(release_notes.main(["9.9.9", "--changelog", str(path)]), 1)

    def test_the_real_changelog_has_notes_for_the_current_release(self):
        text = release_notes.section((ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), "0.1.0")
        self.assertTrue(text and text.strip())


if __name__ == "__main__":
    unittest.main()
