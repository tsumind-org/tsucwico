#!/usr/bin/env python3
"""Tests for tools/check_build_paths.py (ADR-0003 section 12).

Run:  python3 tools/test_check_build_paths.py
"""
from __future__ import annotations

import importlib.util
import pathlib
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("cbp", ROOT / "tools" / "check_build_paths.py")
cbp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cbp)

WS = r"D:\a\tsucwico\tsucwico"
failures = 0


def check(name, cond):
    global failures
    print(("ok  " if cond else "FAIL") + "  " + name)
    failures += 0 if cond else 1


def run(data: bytes, *paths: str) -> int:
    with tempfile.TemporaryDirectory() as d:
        f = pathlib.Path(d) / "bin.exe"
        f.write_bytes(data)
        args = [str(f)]
        for p in paths:
            args += ["--path", p]
        return cbp.main(args)


check("clean binary passes", run(b"\x00panicked at /src/crates/x.rs\x00", WS) == 0)
check("backslash path fails", run(b"x " + WS.encode() + rb"\crates\a.rs", WS) == 1)
check("forward-slash path fails", run(b"x D:/a/tsucwico/tsucwico/crates/a.rs", WS) == 1)
check("UTF-16LE path fails", run(b"\x00" + WS.encode("utf-16-le"), WS) == 1)
check("case-insensitive", run(b"d:\\A\\TSUCWICO\\tsucwico\\x", WS) == 1)
check("trailing separator ignored", run(b"C:\\Users\\runneradmin\\.cargo\\registry", "C:\\Users\\runneradmin\\.cargo\\") == 1)
check("missing --path is a usage error", run(b"", ) == 2)

sys.exit(1 if failures else 0)
