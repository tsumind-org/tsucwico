#!/usr/bin/env python3
"""Sinh khoá updater mới (2026B) cho TsuCwico - CHỈ chủ dự án chạy (ADR-0006).

    python3 scripts/sinh-khoa-updater-2026b.py --ban-cat-2 <thư mục trên ổ khác, vd USB>
    python3 scripts/sinh-khoa-updater-2026b.py --thu          # chạy thử: khoá bỏ đi, không ghi gì ra ngoài

Thứ tự: sinh khoá trong thư mục tạm 700 -> ký thử và tự kiểm -> mã hoá `age` -> cất hai nơi, đọc lại và giải mã được cả hai ->
đặt secret MỚI (hậu tố `_2026B`) vào Environment `ky-updater` qua stdin. Lỗi ở bước nào thì dừng trước bước sau; secret đang
dùng không bị đụng tới. Chỉ in khoá CÔNG KHAI.

- Người nhận `age`: suy từ AGE_IDENTITY trong ~/.config/tsumind/backup-age.env (chính danh tính bộ sao lưu dùng).
- Mất gói `age` hoặc mất danh tính `age` là mất đường cập nhật vĩnh viễn: danh tính cũng phải có bản cất ngoài máy này.
- Mật khẩu khoá truyền qua pty/biến môi trường, không vào tham số dòng lệnh.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
import pathlib
import pty
import re
import secrets
import select
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO, ENV = "tsumind-org/tsucwico", "ky-updater"
CLI = "@tauri-apps/cli@2.13.1"
SECRET_KEY, SECRET_PW = "TAURI_SIGNING_PRIVATE_KEY_2026B", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD_2026B"
NOI_1 = pathlib.Path.home() / ".local/share/tsumind/khoa-updater"
TEN_GOI = "tsucwico-updater-2026b.json.age"
AGE_ENV = pathlib.Path.home() / ".config/tsumind/backup-age.env"


def dung(ly_do: str):
    sys.exit(f"DỪNG: {ly_do}")


def chay(*lenh: str, **kw) -> subprocess.CompletedProcess:
    """Chạy lệnh; lỗi thì dừng mà không in stdout (có thể chứa dữ liệu nhạy cảm)."""
    kq = subprocess.run(lenh, capture_output=True, **kw)
    if kq.returncode:
        dung(f"{lenh[0]} thoát {kq.returncode}")
    return kq


def danh_tinh() -> str:
    if not AGE_ENV.is_file():
        dung(f"không thấy {AGE_ENV}")
    if stat.S_IMODE(AGE_ENV.stat().st_mode) != 0o600:
        dung(f"{AGE_ENV} phải quyền 600")
    kq = chay("bash", "-c", 'set -a; . "$1"; set +a; printf %s "${AGE_IDENTITY:-}"', "_", str(AGE_ENV), text=True)
    if not kq.stdout:
        dung(f"AGE_IDENTITY trống trong {AGE_ENV}")
    return kq.stdout


def sinh_khoa(tep: pathlib.Path, mat_khau: str) -> None:
    """`tauri signer generate` hỏi mật khẩu hai lần trên tty: trả lời qua pty để mật khẩu không nằm trong `ps`."""
    pid, fd = pty.fork()
    if pid == 0:
        os.environ.pop("CI", None)
        os.execvp("npx", ["npx", "--yes", CLI, "signer", "generate", "-w", str(tep)])
    dem, tra_loi, han = b"", 0, time.time() + 180
    while time.time() < han:
        if not select.select([fd], [], [], 1)[0]:
            continue
        try:
            khuc = os.read(fd, 4096)
        except OSError:
            break
        if not khuc:
            break
        dem += khuc
        if tra_loi < 2 and re.search(rb"[Pp]assword[^\n]*: ?$", dem):
            os.write(fd, mat_khau.encode() + b"\n")
            tra_loi, dem = tra_loi + 1, b""
    else:
        os.kill(pid, 9)
    if os.waitpid(pid, 0)[1] != 0 or tra_loi != 2 or not tep.is_file():
        dung("không sinh được khoá")


def ky_thu(khoa: pathlib.Path, mat_khau: str, pub: str, tam: pathlib.Path) -> None:
    mau = tam / "mau.bin"
    mau.write_bytes(secrets.token_bytes(64))
    moi_truong = {k: v for k, v in os.environ.items() if not k.startswith("TAURI_SIGNING")}
    moi_truong |= {"TAURI_SIGNING_PRIVATE_KEY_PATH": str(khoa), "TAURI_SIGNING_PRIVATE_KEY_PASSWORD": mat_khau}
    chay("npx", "--yes", CLI, "signer", "sign", str(mau), env=moi_truong)
    spec = importlib.util.spec_from_file_location("klt", ROOT / ".standards/scripts/kiem-lien-tuc-khoa.py")
    klt = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True  # không để __pycache__ trong .standards
    sys.modules["klt"] = klt
    spec.loader.exec_module(klt)
    loi = klt.minisign_kiem(pub, mau.read_bytes(), (tam / "mau.bin.sig").read_text())
    if loi:
        dung(f"chữ ký thử không đạt: {loi}")


def kiem_nguoi_chay() -> None:
    """Khoá thật chỉ do chủ dự án sinh, ở terminal thật, không qua agent."""
    if any(os.environ.get(b) for b in ("CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT")):
        dung("không sinh khoá thật trong phiên agent; mở cửa sổ terminal riêng")
    if not (sys.stdin.isatty() and sys.stdout.isatty()):
        dung("cần chạy trực tiếp ở terminal, không qua ống hay tệp")


def kiem_noi_2(thu_muc: pathlib.Path) -> None:
    """Bản cất thứ hai phải sống sót khi máy này hỏng: khác ổ với $HOME, không phải RAM, không phải ổ C (nơi WSL đặt VHDX)."""
    if thu_muc.stat().st_dev == pathlib.Path.home().stat().st_dev:
        dung("--ban-cat-2 nằm cùng ổ với $HOME")
    if chay("stat", "-f", "-c", "%T", str(thu_muc), text=True).stdout.strip() in ("tmpfs", "ramfs", "overlayfs"):
        dung("--ban-cat-2 nằm trong RAM hoặc lớp tạm, tắt máy là mất")
    that = thu_muc.resolve()
    if that.parts[:3] == ("/", "mnt", "c"):
        dung("--ban-cat-2 ở ổ C, cùng ổ vật lý với đĩa của WSL; dùng USB hoặc ổ rời")
    print(f"Bản cất thứ hai: {that}")
    if input("Đây phải là USB hoặc ổ rời, không phải ổ cứng trong máy. Đúng thì gõ USB: ").strip().upper() != "USB":
        dung("chưa xác nhận ổ rời")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--ban-cat-2", type=pathlib.Path, help="thư mục cất bản mã hoá thứ hai, trên ổ KHÁC ổ chứa $HOME")
    ap.add_argument("--thu", action="store_true", help="chạy thử với khoá bỏ đi")
    a = ap.parse_args()
    for tin_hieu in (signal.SIGHUP, signal.SIGTERM):  # đóng terminal cũng phải chạy khối dọn ở `finally`
        signal.signal(tin_hieu, lambda *_: sys.exit("DỪNG: bị ngắt"))
    for ct in ("age", "age-keygen", "npx", "shred", "gh"):
        shutil.which(ct) or dung(f"thiếu {ct}")

    os.umask(0o077)
    tam = pathlib.Path(tempfile.mkdtemp())
    try:
        if a.thu:
            dt = [d for d in chay("age-keygen", text=True).stdout.splitlines() if d.startswith("AGE-SECRET-KEY-")][0]
            noi = [tam / "noi1", tam / "noi2"]
            for n in noi:
                n.mkdir()
        else:
            kiem_nguoi_chay()
            if not a.ban_cat_2 or not a.ban_cat_2.is_dir():
                dung("cần --ban-cat-2 <thư mục đang có> trên ổ khác")
            kiem_noi_2(a.ban_cat_2)
            dt = danh_tinh()
            NOI_1.mkdir(mode=0o700, parents=True, exist_ok=True)
            noi = [NOI_1, a.ban_cat_2]
            co = chay("gh", "secret", "list", "-R", REPO, "--env", ENV, text=True).stdout
            if SECRET_KEY in co or SECRET_PW in co:
                dung(f"secret 2026B đã có trong Environment {ENV} - không ghi đè")
        for n in noi:
            if (n / TEN_GOI).exists():
                dung(f"đã có {n / TEN_GOI} - không ghi đè. Lần trước dừng giữa chừng và secret 2026B CHƯA đặt thì đổi tên tệp này rồi chạy lại; đừng xoá")

        khoa = tam / "updater.key"
        mat_khau = secrets.token_urlsafe(32)
        sinh_khoa(khoa, mat_khau)
        pub = pathlib.Path(f"{khoa}.pub").read_text().strip()
        ky_thu(khoa, mat_khau, pub, tam)
        print("1/3 đã sinh khoá, ký thử và tự kiểm đạt")

        nguoi_nhan = chay("age-keygen", "-y", input=dt + "\n", text=True).stdout.strip()
        goi = json.dumps({"key": khoa.read_text(), "password": mat_khau, "public_key": pub}).encode()
        ma = chay("age", "-r", nguoi_nhan, input=goi).stdout
        for n in noi:
            dich = n / TEN_GOI
            with open(dich, "xb") as f:
                f.write(ma)
                f.flush()
                os.fsync(f.fileno())
            if chay("age", "-d", "-i", "-", str(dich), input=(dt + "\n").encode()).stdout != goi:
                dung(f"đọc lại {dich} không khớp")
        print("2/3 đã cất và giải mã lại được cả hai bản mã hoá")

        if a.thu:
            print("3/3 bỏ qua (--thu): không đặt secret")
        else:
            for ten, gt in ((SECRET_KEY, khoa.read_bytes()), (SECRET_PW, mat_khau.encode())):
                chay("gh", "secret", "set", ten, "-R", REPO, "--env", ENV, input=gt)
            print(f"3/3 đã đặt {SECRET_KEY} và {SECRET_PW} vào Environment {ENV}")
            print("Rút USB an toàn: bấm Eject trong Windows trước khi rút.")
            print("Cất thêm danh tính `age` ở nơi ngoài máy này nếu chưa có.")
    finally:
        for tin_hieu in (signal.SIGHUP, signal.SIGTERM, signal.SIGINT):  # đã vào khối dọn thì không cho ngắt giữa chừng
            signal.signal(tin_hieu, signal.SIG_IGN)
        for f in tam.rglob("*"):
            if f.is_file():
                subprocess.run(["shred", "-u", str(f)], capture_output=True)
        shutil.rmtree(tam, ignore_errors=True)
    # Chỉ in khi khoá riêng đã xoá khỏi đĩa: thấy dòng này là đóng terminal được.
    if a.thu:
        print("Chạy thử đạt. Khoá thử đã huỷ, không có gì để điền vào app.")
    else:
        print("KHOÁ CÔNG KHAI (điền vào plugins.updater.pubkey):")
        print(pub)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
