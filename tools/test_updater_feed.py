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


class Signer:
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


OLD, NEW, OTHER = Signer(1), Signer(2), Signer(3)
FIRST, NEXT = "26.12.2801", "26.12.2901"
FEED = "latest-2026b.json"
URL = uf.RELEASES + "/latest/download/"


def state(frozen=None):
    return {"legacy_feed": "latest.json", "feed": FEED, "legacy_key": "k", "frozen_at": frozen}


def conf(pinned=NEW, feed=FEED):
    return {"plugins": {"updater": {"pubkey": pinned.pub, "endpoints": [URL + feed]}}}


def draft(version: str, signer: Signer = NEW, legacy: Signer = OLD):
    """The files release.yml has on disk before `split`, and the legacy signature next to them."""
    d = pathlib.Path(tempfile.mkdtemp(dir=TMP))
    data = f"installer {version}".encode()
    (d / f"tsucwico_{version}_windows-x64-setup.exe").write_bytes(data)
    entry = {"signature": signer.sign(data, version), "url": f"{uf.RELEASES}/download/v{version}/setup.exe"}
    (d / "latest.json").write_text(json.dumps({"version": version, "platforms": {
        "windows-x86_64": entry, "windows-x86_64-nsis": entry}}))
    side = pathlib.Path(tempfile.mkdtemp(dir=TMP)) / "legacy.sig"
    side.write_text(legacy.sign(data, version))
    return d, side


def refused(fn, *a, **k) -> bool:
    try:
        fn(*a, **k)
    except uf.FeedError:
        return True
    return False


def accepts(signer: Signer, d: pathlib.Path, name: str, source: pathlib.Path | None = None) -> bool:
    """Would a copy pinning `signer` and reading feed `name` install what it is offered?"""
    feed = json.loads((d / name).read_text())
    data = uf.package(source or d)
    return all(uf._minisign_verify(signer.pub, data, p["signature"]) is None for p in feed["platforms"].values())


def version(d, name):
    return json.loads((d / name).read_text())["version"]


with tempfile.TemporaryDirectory() as TMP:
    check("legacy key still pinned: refused", refused(uf.check, state(), conf(OLD), OLD.pub))
    check("legacy endpoint still used: refused", refused(uf.check, state(), conf(feed="latest.json"), OLD.pub))
    for name, key in (("empty", ""), ("placeholder", "PUT-KEY-HERE"), ("legacy key with a newline", OLD.pub + "\n")):
        bad_conf = conf()
        bad_conf["plugins"]["updater"]["pubkey"] = key
        check(f"pinned key {name}: refused", refused(uf.check, state(), bad_conf, OLD.pub))
    for name, url in (("http", (URL + FEED).replace("https", "http")), ("another repo", (URL + FEED).replace("tsumind-org", "x"))):
        bad_conf = conf()
        bad_conf["plugins"]["updater"]["endpoints"].append(url)
        check(f"endpoint on {name}: refused", refused(uf.check, state(), bad_conf, OLD.pub))
    check("new key and endpoint: accepted", not refused(uf.check, state(), conf(), OLD.pub))

    for v in (FIRST, NEXT):  # any number of releases before freezing, none of them special
        d, sig = draft(v)
        uf.split(state(), conf(), OLD.pub, d, legacy_sig=sig)
        check(f"{v}: old copies are offered it and accept it", version(d, "latest.json") == v and accepts(OLD, d, "latest.json"))
        check(f"{v}: new copies are offered it and accept it", version(d, FEED) == v and accepts(NEW, d, FEED))
        check(f"{v}: neither accepts the other's feed", not accepts(OLD, d, FEED) and not accepts(NEW, d, "latest.json"))
    frozen = d

    d, sig = draft(FIRST)
    check("pinned key is not the pair of the signing secret: refused",
          refused(uf.split, state(), conf(OTHER), OLD.pub, d, legacy_sig=sig))
    d, sig = draft(FIRST, signer=OLD)
    check("package signed with the legacy key only: refused", refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=sig))
    d, sig = draft(FIRST, legacy=NEW)
    check("legacy signature from the wrong key: refused", refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=sig))
    d, _ = draft(FIRST)
    check("no legacy signature before freezing: refused", refused(uf.split, state(), conf(), OLD.pub, d))
    d, sig = draft(FIRST)
    next(d.glob("*-setup.exe")).write_bytes(b"other bytes")
    check("package changed after signing: refused", refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=sig))
    d, sig = draft(FIRST)
    (d / "second-setup.exe").write_bytes(b"x")
    check("two installers: refused", refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=sig))

    d, _ = draft(FIRST)
    side = d / "legacy.sig"
    side.write_text(OLD.sign(uf.package(d), NEXT))
    check("legacy signature names another version: refused", refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=side))
    d, sig = draft(FIRST)
    feed = json.loads((d / "latest.json").read_text())
    (d / "latest.json").write_text(json.dumps({**feed, "version": NEXT}))
    check("feed names another version than the signature: refused",
          refused(uf.split, state(), conf(), OLD.pub, d, legacy_sig=sig))

    LATER = "26.12.3001"
    d, _ = draft(LATER)
    uf.split(state("v" + NEXT), conf(), OLD.pub, d, frozen_dir=frozen)
    check("frozen: old copies stay on the last release they can install",
          (d / "latest.json").read_bytes() == (frozen / "latest.json").read_bytes() and accepts(OLD, d, "latest.json", frozen))
    check("frozen: that release then takes the newest one", version(d, FEED) == LATER and accepts(NEW, d, FEED))
    for name, change in (("only pins the legacy key", lambda b: b.unlink()),
                         ("names another version in its new feed", lambda b: b.write_text(b.read_text().replace(NEXT, FIRST))),
                         ("has a new feed signed by another key", lambda b: b.write_text(json.dumps({
                             "version": NEXT, "platforms": {"windows-x86_64": {
                                 "signature": OTHER.sign(uf.package(b.parent), NEXT), "url": f"{uf.RELEASES}/download/v1/x"}}})))):
        stop, stop_sig = draft(NEXT)
        uf.split(state(), conf(), OLD.pub, stop, legacy_sig=stop_sig)
        change(stop / FEED)
        d, _ = draft(LATER)
        before = (d / "latest.json").read_bytes()
        check(f"frozen: a release that {name}: refused, nothing written",
              refused(uf.split, state("v" + NEXT), conf(), OLD.pub, d, frozen_dir=stop)
              and (d / "latest.json").read_bytes() == before and not (d / FEED).exists())
    d, _ = draft(FIRST)
    feed = json.loads((d / "latest.json").read_text())
    api = "https://api.github.com/repos/{}/tsucwico/releases/assets/7298"
    for name, url, ok in (("the API form tauri-action writes", api.format("tsumind-org"), True), ("another owner", api.format("x"), False),
                          ("another host", "https://example.com/setup.exe", False)):
        feed["platforms"]["windows-x86_64"]["url"] = url
        check(f"package URL, {name}: {'accepted' if ok else 'refused'}",
              refused(uf.verify_feed, feed, uf.package(d), NEW.pub) != ok)

    d, sig = draft(LATER)
    check("frozen: missing files of the frozen release: refused",
          refused(uf.split, state("v" + NEXT), conf(), OLD.pub, d, legacy_sig=sig))
    bad, bad_sig = draft(NEXT)
    uf.split(state(), conf(), OLD.pub, bad, legacy_sig=bad_sig)
    (bad / "latest.json").write_bytes((bad / FEED).read_bytes())  # complete, but the new key signed the legacy feed
    check("frozen: a release the legacy key did not sign: refused",
          refused(uf.split, state("v" + NEXT), conf(), OLD.pub, d, frozen_dir=bad))

real = uf.load(uf.STATE)
check("the state file names a published key", bool(uf.legacy_pubkey(real, uf.load(uf.KEYS))))
check("an unknown legacy key: refused", refused(uf.legacy_pubkey, {"legacy_key": "?"}, uf.load(uf.KEYS)))
check("the two feeds have different names", real["feed"] != real["legacy_feed"])
with contextlib.redirect_stdout(io.StringIO()) as out:
    rc = uf.main(["frozen-at"])
check("frozen-at prints the state", rc == 0 and out.getvalue().strip() == (real["frozen_at"] or ""))

print(f"\n{failures} failure(s)")
sys.exit(1 if failures else 0)
