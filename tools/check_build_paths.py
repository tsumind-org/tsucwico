#!/usr/bin/env python3
"""Fail if a release binary still carries a path of the build machine (ADR-0003 section 12, APP_INTEGRITY 5.2).

    python3 tools/check_build_paths.py <binary>... --path <dir> [--path <dir>]...

Each --path is searched in both separator styles (C:\\x\\y and C:/x/y), as UTF-8 and UTF-16LE.
release.yml remaps the workspace and CARGO_HOME with --remap-path-prefix; this proves it worked.
Standard library only.
"""

import sys


def needles(path):
    out = set()
    for p in {path, path.replace("\\", "/"), path.replace("/", "\\")}:
        p = p.rstrip("\\/")
        if len(p) < 4:
            raise SystemExit(f"--path too short to search for: {p!r}")
        out.add(p.encode("utf-8"))
        out.add(p.encode("utf-16-le"))
    return out


def scan(data, paths):
    """Return the paths found in data (case-insensitive: Windows paths are)."""
    low = data.lower()
    return [p for p in paths if any(n.lower() in low for n in needles(p))]


def main(argv):
    bins, paths = [], []
    it = iter(argv)
    for a in it:
        if a == "--path":
            paths.append(next(it, ""))
        else:
            bins.append(a)
    if not bins or not paths or not all(paths):
        print(__doc__, file=sys.stderr)
        return 2
    bad = 0
    for b in bins:
        with open(b, "rb") as f:
            found = scan(f.read(), paths)
        if found:
            bad += 1
            print(f"::error::{b} still contains build-machine path(s): {', '.join(found)}")
        else:
            print(f"ok  {b}: none of {len(paths)} build path(s) present")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
