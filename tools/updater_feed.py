#!/usr/bin/env python3
"""
Two update feeds, so the updater key can change without stranding anyone (ADR-0006).

An installed copy trusts exactly one minisign key. The key therefore changes
through a *bridge* release: signed with the legacy key, carrying the new one.

    copies before the bridge   read latest.json        -> the bridge, for ever
    the bridge and later       read latest-2026b.json  -> the newest release

`docs/key-continuity/updater-feeds.json` holds the state:

    bridge_tag: null       the release being built IS the bridge (legacy key)
    bridge_tag: "v26..."   the bridge is out; releases use the new key and
                           latest.json is copied from the bridge, unchanged

Commands (release.yml):

    updater_feed.py key    [--tag TAG]            "legacy" or "2026B": who signs
    updater_feed.py check  [--tag TAG]            refuse a release with the wrong key pinned
    updater_feed.py split  --tag TAG --dir DIR [--bridge-dir DIR]
                           DIR holds the draft's files; writes both feeds there
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
STATE = ROOT / "docs" / "key-continuity" / "updater-feeds.json"
TAURI_CONF = ROOT / "app" / "src-tauri" / "tauri.conf.json"
MINISIGN = ROOT / ".standards" / "scripts" / "kiem-lien-tuc-khoa.py"


class FeedError(Exception):
    """The release must not go out like this."""


def _minisign_verify(pubkey: str, data: bytes, signature: str) -> str | None:
    """None when the signature is good, otherwise what is wrong with it."""
    spec = importlib.util.spec_from_file_location("kiem_lien_tuc_khoa", MINISIGN)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True  # no __pycache__ inside .standards
    # dataclasses/annotations in the module look themselves up by name
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    try:
        return module.minisign_kiem(pubkey, data, signature)
    except Exception as e:  # malformed key or signature: never a pass
        return str(e) or type(e).__name__


def load(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def signer(state: dict, tag: str | None) -> str:
    """Re-running the bridge's own tag must keep using the legacy key."""
    bridge = state["bridge_tag"]
    return "legacy" if bridge is None or bridge == tag else "2026B"


def check(state: dict, conf: dict) -> None:
    updater = conf["plugins"]["updater"]
    if updater["pubkey"] == state["legacy_pubkey"]:
        raise FeedError("tauri.conf.json still pins the legacy key - put the new public key in first (ADR-0006)")
    wanted = f"/releases/latest/download/{state['feed']}"
    endpoints = updater["endpoints"]
    if not endpoints or not all(e.endswith(wanted) for e in endpoints):
        raise FeedError(f"every updater endpoint must end with {wanted} (ADR-0006), found {endpoints}")


def verify_feed(feed: dict, directory: pathlib.Path, pubkey: str) -> None:
    """Every platform's signature must be good, under `pubkey`, for a file in `directory`."""
    platforms = feed.get("platforms") or {}
    if not platforms:
        raise FeedError("the feed lists no platform - no update would be delivered")
    payloads = [p for p in sorted(directory.glob("*-setup.exe")) if p.is_file()]
    if not payloads:
        raise FeedError(f"no *-setup.exe in {directory}")
    contents = [p.read_bytes() for p in payloads]
    for name, platform in platforms.items():
        problems = [_minisign_verify(pubkey, data, platform.get("signature", "")) for data in contents]
        if None not in problems:
            raise FeedError(f"{name}: installed copies would reject this package ({problems[0]})")


def split(state: dict, conf: dict, tag: str, directory: pathlib.Path,
          bridge_dir: pathlib.Path | None) -> None:
    check(state, conf)
    legacy_file = directory / state["legacy_feed"]
    built = legacy_file.read_bytes()
    built_feed = json.loads(built)

    if signer(state, tag) == "legacy":
        # The bridge: the same feed for both, signed with the key old copies trust.
        verify_feed(built_feed, directory, state["legacy_pubkey"])
        (directory / state["feed"]).write_bytes(built)
        return

    verify_feed(built_feed, directory, conf["plugins"]["updater"]["pubkey"])
    if bridge_dir is None:
        raise FeedError(f"--bridge-dir with the files of {state['bridge_tag']} is required after the bridge")
    frozen = (bridge_dir / state["legacy_feed"]).read_bytes()
    verify_feed(json.loads(frozen), bridge_dir, state["legacy_pubkey"])
    if json.loads(frozen).get("version") == built_feed.get("version"):
        raise FeedError("the bridge and this release carry the same version")
    (directory / state["feed"]).write_bytes(built)
    legacy_file.write_bytes(frozen)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.strip().splitlines()[0])
    parser.add_argument("command", choices=("key", "check", "split"))
    parser.add_argument("--tag")
    parser.add_argument("--dir", type=pathlib.Path)
    parser.add_argument("--bridge-dir", type=pathlib.Path)
    args = parser.parse_args(argv)
    state, conf = load(STATE), load(TAURI_CONF)
    try:
        if args.command == "key":
            print(signer(state, args.tag))
        elif args.command == "check":
            check(state, conf)
            print("  updater key and endpoint are ready for a release")
        else:
            if not args.tag or not args.dir:
                parser.error("split needs --tag and --dir")
            split(state, conf, args.tag, args.dir, args.bridge_dir)
            print(f"  wrote {state['legacy_feed']} and {state['feed']}")
    except (FeedError, OSError, ValueError, KeyError) as e:
        print(f"::error::{e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
