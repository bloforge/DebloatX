"""Tests for tools/check_patch.py. Run with: python -m unittest discover -s tools"""

import json
import tempfile
import unittest
from pathlib import Path

import check_patch

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "site" / "data" / "catalog.json"


def write_reg(directory: Path, text: str, name: str = "test.reg") -> Path:
    path = directory / name
    path.write_bytes(b"\xff\xfe" + text.encode("utf-16-le"))
    return path


class CheckPatchTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_shipped_safe_patch_passes(self):
        code = check_patch.main([str(ROOT / "patches" / "safe.reg"), "--catalog", str(CATALOG), "--preset", "safe"])
        self.assertEqual(code, 0)

    def test_the_shipped_all_patch_passes(self):
        code = check_patch.main([str(ROOT / "patches" / "all.reg"), "--catalog", str(CATALOG), "--preset", "all"])
        self.assertEqual(code, 0)

    def test_a_missing_byte_order_mark_is_rejected(self):
        path = self.dir / "plain.reg"
        path.write_text("Windows Registry Editor Version 5.00\r\n", encoding="utf-8")
        self.assertEqual(check_patch.main([str(path)]), 1)

    def test_a_wrong_header_is_rejected(self):
        path = write_reg(self.dir, "Windows Registry Editor\r\n")
        self.assertEqual(check_patch.main([str(path)]), 1)

    def test_an_unknown_root_is_rejected(self):
        text = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_CLASSES_ROOT\\Foo]\r\n\"A\"=dword:00000001\r\n"
        errors, _ = check_patch.check_text(text)
        self.assertTrue(any("unknown root" in e for e in errors))

    def test_a_value_before_any_section_is_rejected(self):
        text = "Windows Registry Editor Version 5.00\r\n\"A\"=dword:00000001\r\n"
        errors, _ = check_patch.check_text(text)
        self.assertTrue(any("before any section" in e for e in errors))

    def test_a_short_dword_is_rejected(self):
        text = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_CURRENT_USER\\Foo]\r\n\"A\"=dword:1\r\n"
        errors, _ = check_patch.check_text(text)
        self.assertTrue(errors)

    def test_bare_line_feeds_are_rejected(self):
        text = "Windows Registry Editor Version 5.00\n\n[HKEY_CURRENT_USER\\Foo]\n"
        errors, _ = check_patch.check_text(text)
        self.assertTrue(any("LF" in e for e in errors))

    def test_a_value_not_in_the_catalog_is_rejected(self):
        catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
        dwords = [("HKEY_CURRENT_USER", "Software\\Nothing", "Made", 1)]
        problems = check_patch.check_catalog(dwords, catalog, None)
        self.assertTrue(any("not in the catalog" in p for p in problems))

    def test_a_patch_missing_part_of_its_preset_is_rejected(self):
        catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
        problems = check_patch.check_catalog([], catalog, "safe")
        self.assertTrue(any("should set" in p for p in problems))

    def test_deletions_are_allowed(self):
        text = "Windows Registry Editor Version 5.00\r\n\r\n[HKEY_CURRENT_USER\\Foo]\r\n\"A\"=-\r\n"
        errors, dwords = check_patch.check_text(text)
        self.assertEqual(errors, [])
        self.assertEqual(dwords, [])


if __name__ == "__main__":
    unittest.main()
