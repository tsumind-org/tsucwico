#!/usr/bin/env python3
"""
Two update feeds, so the updater key can change without stranding anyone (ADR-0006).

An installed copy trusts exactly one minisign key, the one compiled into it.
Every release is built and signed with the key `tauri.conf.json` pins. Copies
that pin the previous key read another feed:

    latest-2026b.json   copies pinning the current key -> always the newest release
    latest.json         copies pinning the legacy key  -> the same package, signed
                        a second time with the legacy key

`docs/key-continuity/updater-feeds.json` holds the state. `frozen_at: null` means
both feeds move together. Once the legacy key is retired, `frozen_at` names the
last release it signed, and latest.json is copied from that release unchanged.

Commands (release.yml):

    updater_feed.py check                refuse to release while the legacy key is still pinned
    updater_feed.py frozen-at            print the frozen release's tag, or nothing
    updater_feed.py split --dir DIR (--legacy-sig FILE | --frozen-dir DIR)
                                         DIR holds the draft's files; writes both feeds there
"""
from __future__ import annotations

import argparse
import base64
import copy
import importlib.util
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
STATE = ROOT / "docs" / "key-continuity" / "updater-feeds.json"
KEYS = ROOT / "docs" / "key-continuity" / "tsucwico.json"
TAURI_CONF = ROOT / "app" / "src-tauri" / "tauri.conf.json"
RELEASES = "https://github.com/tsumind-org/tsucwico/releases"
# tauri-action writes the API form of an asset URL, a hand-made feed the browser form.
PACKAGE_URL = re.compile(r"https://(github\.com/tsumind-org/tsucwico/releases/download/[\w.-]+/[\w.-]+"
                         r"|api\.github\.com/repos/tsumind-org/tsucwico/releases/assets/\d+)")
MINISIGN = ROOT / ".standards" / "scripts" / "kiem-lien-tuc-khoa.py"


class FeedError(Exception):
    """The release must not go out like this."""


def _minisign_verify(pubkey: str, data: bytes, signature: str) -> str | None:
    """None when the signature is good, otherwise what is wrong with it."""
    spec = importlib.util.spec_from_file_location("kiem_lien_tuc_khoa", MINISIGN)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True  # no __pycache__ inside .standards/
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    try:
        return module.minisign_kiem(pubkey, data, signature)
    except Exception as e:  # malformed key or signature: never a pass
        return str(e) or type(e).__name__


def load(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def legacy_pubkey(state: dict, keys: dict) -> str:
    """The published key-continuity statement is the one place that key is written down."""
    found = [k["public_key"] for k in keys["keys"] if k["id"] == state["legacy_key"]]
    if len(found) != 1:
        raise FeedError(f"docs/key-continuity/tsucwico.json must list `{state['legacy_key']}` exactly once")
    return found[0]


def key_id(pubkey: str) -> bytes:
    """The minisign key id. Comparing ids, not text, sees through whitespace; an empty or placeholder key has none."""
    try:
        lines = base64.b64decode("".join(pubkey.split()), validate=True).decode("utf-8").splitlines()
        raw = base64.b64decode(lines[1], validate=True)
    except (ValueError, IndexError):
        raise FeedError("plugins.updater.pubkey is not a minisign public key") from None
    if len(raw) != 42 or raw[:2] != b"Ed":
        raise FeedError("plugins.updater.pubkey is not a minisign public key")
    return raw[2:10]


def check(state: dict, conf: dict, legacy: str) -> None:
    updater = conf["plugins"]["updater"]
    if key_id(updater["pubkey"]) == key_id(legacy):
        raise FeedError("tauri.conf.json still pins the legacy key - put the new public key in first (ADR-0006)")
    wanted = f"{RELEASES}/latest/download/{state['feed']}"
    endpoints = updater["endpoints"]
    if not endpoints or any(e != wanted for e in endpoints):
        raise FeedError(f"every updater endpoint must be {wanted} (ADR-0006), found {endpoints}")


def package(directory: pathlib.Path) -> bytes:
    found = sorted(directory.glob("*-setup.exe"))
    if len(found) != 1:
        raise FeedError(f"expected one *-setup.exe in {directory}, found {len(found)}")
    return found[0].read_bytes()


def signed_version(signature: str) -> str | None:
    """The version inside the signed comment; copies built with requireSignedVersion compare it with the feed's."""
    lines = base64.b64decode(signature).decode("utf-8").splitlines()
    fields = lines[2].removeprefix("trusted comment: ").split("\t")
    return next((f.removeprefix("version:") for f in fields if f.startswith("version:")), None)


def verify_feed(feed: dict, data: bytes, pubkey: str) -> None:
    """Every platform of the feed must carry a good signature of `data` under `pubkey`."""
    platforms = feed.get("platforms") or {}
    if not platforms:
        raise FeedError("the feed lists no platform - no update would be delivered")
    for name, platform in platforms.items():
        if not PACKAGE_URL.fullmatch(str(platform.get("url", ""))):
            raise FeedError(f"{name}: the package must be an asset of {RELEASES}")
        problem = _minisign_verify(pubkey, data, platform.get("signature", ""))
        if problem:
            raise FeedError(f"{name}: installed copies would reject this package ({problem})")
        signed = signed_version(platform["signature"])
        if signed != feed.get("version"):
            raise FeedError(f"{name}: the signature names version {signed}, the feed {feed.get('version')}")


def split(state: dict, conf: dict, legacy: str, directory: pathlib.Path,
          legacy_sig: pathlib.Path | None = None, frozen_dir: pathlib.Path | None = None) -> None:
    check(state, conf, legacy)
    legacy_file = directory / state["legacy_feed"]
    built = legacy_file.read_bytes()
    feed = json.loads(built)
    data = package(directory)
    # Proves the pinned public key and the signing secret are one pair, not just that the key changed.
    verify_feed(feed, data, conf["plugins"]["updater"]["pubkey"])

    if state["frozen_at"] is None:
        if legacy_sig is None:
            raise FeedError("--legacy-sig is required until the legacy feed is frozen (ADR-0006)")
        old = copy.deepcopy(feed)
        for platform in old["platforms"].values():
            platform["signature"] = legacy_sig.read_text(encoding="utf-8").strip()
        verify_feed(old, data, legacy)
        out = json.dumps(old, ensure_ascii=False, indent=2).encode()
    else:
        if frozen_dir is None:
            raise FeedError(f"--frozen-dir with the files of {state['frozen_at']} is required (ADR-0006)")
        out = (frozen_dir / state["legacy_feed"]).read_bytes()
        frozen, frozen_data = json.loads(out), package(frozen_dir)
        verify_feed(frozen, frozen_data, legacy)
        # That release must itself pin the current key. If it still pinned the legacy one it would keep
        # reading the frozen feed, and every old copy would stop there for good.
        bridge_file = frozen_dir / state["feed"]
        if not bridge_file.is_file():
            raise FeedError(f"{state['frozen_at']} has no {state['feed']}: it pins the legacy key and cannot be the last stop")
        bridge = json.loads(bridge_file.read_bytes())
        verify_feed(bridge, frozen_data, conf["plugins"]["updater"]["pubkey"])
        if bridge["version"] != frozen["version"]:
            raise FeedError(f"the two feeds of {state['frozen_at']} name different versions")

    (directory / state["feed"]).write_bytes(built)
    legacy_file.write_bytes(out)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.strip().splitlines()[0])
    parser.add_argument("command", choices=("check", "frozen-at", "split"))
    parser.add_argument("--dir", type=pathlib.Path)
    parser.add_argument("--legacy-sig", type=pathlib.Path)
    parser.add_argument("--frozen-dir", type=pathlib.Path)
    args = parser.parse_args(argv)
    try:
        state, conf = load(STATE), load(TAURI_CONF)
        legacy = legacy_pubkey(state, load(KEYS))
        if args.command == "frozen-at":
            print(state["frozen_at"] or "")
        elif args.command == "check":
            check(state, conf, legacy)
            print("  updater key and endpoint are ready for a release")
        else:
            if not args.dir:
                parser.error("split needs --dir")
            split(state, conf, legacy, args.dir, args.legacy_sig, args.frozen_dir)
            print(f"  wrote {state['legacy_feed']} and {state['feed']}")
    except (FeedError, OSError, ValueError, KeyError) as e:
        print(f"::error::{e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
