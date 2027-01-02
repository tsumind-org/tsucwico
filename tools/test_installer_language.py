#!/usr/bin/env python3
"""The Windows installer must speak Vietnamese only.

Run:  python3 tools/test_installer_language.py
"""
from __future__ import annotations

import json
import pathlib
import re
import unittest

TAURI = pathlib.Path(__file__).resolve().parent.parent / "app" / "src-tauri"
ENGLISH = re.compile(r"\b(Next|Back|Cancel|Install|Uninstall|Finish|Close)\b")


class InstallerLanguage(unittest.TestCase):
    def setUp(self) -> None:
        conf = json.loads((TAURI / "tauri.conf.json").read_text(encoding="utf-8"))
        self.nsis = conf["bundle"]["windows"]["nsis"]

    def test_only_vietnamese(self) -> None:
        self.assertEqual(self.nsis["languages"], ["Vietnamese"])
        self.assertIs(self.nsis["displayLanguageSelector"], False)

    def test_no_english_label(self) -> None:
        text = (TAURI / self.nsis["customLanguageFiles"]["Vietnamese"]).read_text(encoding="utf-8")
        strings = re.findall(r'^LangString (\w+) \$\{LANG_VIETNAMESE\} "(.*)"$', text, re.M)
        self.assertEqual(len(strings), text.count("\nLangString "))
        self.assertGreaterEqual(len(strings), 28)
        for key, value in strings:
            self.assertIsNone(ENGLISH.search(value), key)

    def test_hooks(self) -> None:
        hooks = (TAURI / self.nsis["installerHooks"]).read_text(encoding="utf-8")
        for value in re.findall(r'^\s*(?:DetailPrint|MessageBox\s+\S+)\s+"(.*?)"', hooks, re.M):
            self.assertIsNone(ENGLISH.search(value), value)


if __name__ == "__main__":
    unittest.main()
