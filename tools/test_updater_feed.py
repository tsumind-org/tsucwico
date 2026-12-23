#!/usr/bin/env python3
"""Tests for tools/updater_feed.py (ADR-0006), with throw-away keys.

Run:  python3 tools/test_updater_feed.py
"""
from __future__ import annotations

import base64
import contextlib
import hashlib
import importlib.util
import io
import json
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True

ROOT = pathlib.Path(__file__).resolve().parent.parent


def module(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    sys.modules[name] = m
    spec.loader.exec_module(m)
    return m


uf = module("uf", ROOT / "tools" / "updater_feed.py")
ed = module("ed", uf.MINISIGN)
failures = 0


def check(name, cond):
    global failures
    print(("ok  " if cond else "FAIL") + "  " + name)
    failures += 0 if cond else 1


def b64(b: bytes) -> str:
    return base64.b64encode(b).decode()


class Key:
    def __init__(self, n: int):
        self.seed, self.id = bytes([n]) * 32, bytes([n]) * 8
        raw = b"Ed" + self.id + ed.ed25519_khoa_cong_khai(self.seed)
        self.pub = b64(f"untrusted comment: test\n{b64(raw)}\n".encode())

    def sign(self, data: bytes, version: str) -> str:
        sig = ed.ed25519_ky(self.seed, hashlib.blake2b(data, digest_size=64).digest())
        trusted = f"timestamp:1\tfile:x\tversion:{version}"
        whole = ed.ed25519_ky(self.seed, sig + trusted.encode())
        return b64(f"untrusted comment: test\n{b64(b'ED' + self.id + sig)}\n"
                   f"trusted comment: {trusted}\n{b64(whole)}\n".encode())


OLD, NEW = Key(1), Key(2)
T, NEXT = "v26.12.2801", "v26.12.2901"
FEED = "latest-2026b.json"
URL = "https://github.com/o/r/releases/latest/download/"


def state(bridge):
    return {"legacy_feed": "latest.json", "feed": FEED, "legacy_pubkey": OLD.pub, "bridge_tag": bridge}


def conf(key=NEW, feed=FEED):
    return {"plugins": {"updater": {"pubkey": key.pub, "endpoints": [URL + feed]}}}


def draft(tag: str, key: Key) -> pathlib.Path:
    d = pathlib.Path(tempfile.mkdtemp(dir=TMP))
    data = f"installer {tag}".encode()
    (d / f"tsucwico_{tag[1:]}_windows-x64-setup.exe").write_bytes(data)
    feed = {"version": tag[1:], "platforms": {"windows-x86_64": {"signature": key.sign(data, tag[1:]), "url": tag}}}
    (d / "latest.json").write_text(json.dumps(feed))
    return d


def refused(fn, *a) -> bool:
    try:
        fn(*a)
    except uf.FeedError:
        return True
    return False


def version(d, name):
    return json.loads((d / name).read_text())["version"]


with tempfile.TemporaryDirectory() as TMP:
    check("before the bridge the legacy key signs", uf.signer(state(None), T) == "legacy")
    check("re-running the bridge's tag keeps the legacy key", uf.signer(state(T), T) == "legacy")
    check("after the bridge the new key signs", uf.signer(state(T), NEXT) == "2026B")

    check("legacy key still pinned: refused", refused(uf.check, state(None), conf(key=OLD)))
    check("legacy endpoint still used: refused", refused(uf.check, state(None), conf(feed="latest.json")))
    check("new key and endpoint: accepted", not refused(uf.check, state(None), conf()))

    bridge = draft(T, OLD)
    uf.split(state(None), conf(), T, bridge, None)
    check("bridge: old copies are offered the bridge", version(bridge, "latest.json") == T[1:])
    check("bridge: both feeds are the same", (bridge / "latest.json").read_bytes() == (bridge / FEED).read_bytes())
    check("bridge signed with the new key: refused", refused(uf.split, state(None), conf(), T, draft(T, NEW), None))

    nxt = draft(NEXT, NEW)
    uf.split(state(T), conf(), NEXT, nxt, bridge)
    check("after: old copies are still offered the bridge",
          (nxt / "latest.json").read_bytes() == (bridge / "latest.json").read_bytes())
    check("after: the bridge is offered the next release", version(nxt, FEED) == NEXT[1:])
    package = (nxt / f"tsucwico_{NEXT[1:]}_windows-x64-setup.exe").read_bytes()
    signature = json.loads((nxt / FEED).read_text())["platforms"]["windows-x86_64"]["signature"]
    check("after: the bridge accepts it", uf._minisign_verify(NEW.pub, package, signature) is None)
    check("after: a copy older than the bridge would not", uf._minisign_verify(OLD.pub, package, signature) is not None)
    check("after: a package signed with the legacy key is refused",
          refused(uf.split, state(T), conf(), NEXT, draft(NEXT, OLD), bridge))
    check("after: no bridge files is refused", refused(uf.split, state(T), conf(), NEXT, draft(NEXT, NEW), None))
    forged = draft(T, NEW)
    check("after: a bridge not signed with the legacy key is refused",
          refused(uf.split, state(T), conf(), NEXT, draft(NEXT, NEW), forged))
    changed = draft(NEXT, NEW)
    next(changed.glob("*-setup.exe")).write_bytes(b"other bytes")
    check("a package changed after signing is refused", refused(uf.split, state(T), conf(), NEXT, changed, bridge))

real = uf.load(uf.STATE)
check("the state file names the key every released copy pins",
      real["legacy_pubkey"] == json.loads((ROOT / "docs/key-continuity/tsucwico.json").read_text())["keys"][0]["public_key"])
check("the two feeds have different names", real["feed"] != real["legacy_feed"])
with contextlib.redirect_stdout(io.StringIO()) as out:
    rc = uf.main(["key", "--tag", T])
check("the key command prints one of the two names", rc == 0 and out.getvalue().strip() in ("legacy", "2026B"))

print(f"\n{failures} failure(s)")
sys.exit(1 if failures else 0)
