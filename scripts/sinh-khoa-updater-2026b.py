#!/usr/bin/env python3
"""Sinh khoá updater mới (2026B) cho TsuCwico (ADR-0006).

Qua kho khoá mã hoá `tsu-kho` (cách đang dùng, agent chạy được; M = tsumind-org/tsucwico/ky-cap-nhat/tauri-updater-2026b):

    tsu-kho tao M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-tao
    tsu-kho chay M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-kiem            # ở MÁY KHÁC, gửi dòng bằng chứng về
    tsu-kho chay M -- python3 scripts/sinh-khoa-updater-2026b.py --kho-dat-secret <dòng bằng chứng>

Chủ dự án tự chạy ở terminal:

    python3 scripts/sinh-khoa-updater-2026b.py --ban-cat-2 <thư mục trên ổ khác, vd USB>
    python3 scripts/sinh-khoa-updater-2026b.py --ban-cat-2-tai-len <thư mục tải về của trình duyệt>
    python3 scripts/sinh-khoa-updater-2026b.py --thu          # chạy thử: khoá bỏ đi, không ghi gì ra ngoài
    python3 scripts/sinh-khoa-updater-2026b.py --thu --ban-cat-2-tai-len <thư mục bất kỳ>    # chạy thử chế độ tải lên

Chế độ kho: chỉ đặt secret khi máy khác đã mở được bản cất và ký được bằng khoá đó (bằng chứng là chữ ký, không phải bí mật).

Thứ tự hai chế độ ở terminal: sinh khoá trong thư mục tạm 700 -> ký thử và tự kiểm -> mã hoá `age` -> cất hai nơi, đọc lại và giải mã được cả hai ->
đặt secret MỚI (hậu tố `_2026B`) vào Environment `ky-updater` qua stdin. Lỗi ở bước nào thì dừng trước bước sau; secret đang
dùng không bị đụng tới. Chỉ in khoá CÔNG KHAI.

Chế độ `--ban-cat-2-tai-len`: bản thứ hai nằm ở kho lưu trữ ngoài máy của chủ dự án. Bản rõ bị huỷ trước khi chờ tải lên; secret chỉ được đặt
từ chính tệp đã tải về lại từ kho đó. Bị ngắt giữa chừng thì chạy lại đúng lệnh: script làm tiếp từ bản cất trên máy, không sinh khoá mới.

- Người nhận `age`: suy từ AGE_IDENTITY trong ~/.config/tsumind/backup-age.env (chính danh tính bộ sao lưu dùng).
- Mất gói `age` hoặc mất danh tính `age` là mất đường cập nhật vĩnh viễn: danh tính cũng phải có bản cất ngoài máy này.
- Mật khẩu khoá truyền qua pty/biến môi trường, không vào tham số dòng lệnh.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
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
import socket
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
TEN_TRONG_KHO = "tsucwico-updater-2026b.json"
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


def ky(khoa: pathlib.Path, mat_khau: str, noi_dung: bytes, tam: pathlib.Path) -> str:
    mau = tam / "mau.bin"
    mau.write_bytes(noi_dung)
    moi_truong = {k: v for k, v in os.environ.items() if not k.startswith("TAURI_SIGNING")}
    moi_truong |= {"TAURI_SIGNING_PRIVATE_KEY_PATH": str(khoa), "TAURI_SIGNING_PRIVATE_KEY_PASSWORD": mat_khau}
    chay("npx", "--yes", CLI, "signer", "sign", str(mau), env=moi_truong)
    return (tam / "mau.bin.sig").read_text().strip()


def kiem_chu_ky(pub: str, noi_dung: bytes, chu_ky: str) -> str | None:
    """Trả lý do khi chữ ký không đạt."""
    spec = importlib.util.spec_from_file_location("klt", ROOT / ".standards/scripts/kiem-lien-tuc-khoa.py")
    klt = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True  # không để __pycache__ trong .standards
    sys.modules["klt"] = klt
    spec.loader.exec_module(klt)
    return klt.minisign_kiem(pub, noi_dung, chu_ky)


def ky_thu(khoa: pathlib.Path, mat_khau: str, pub: str, tam: pathlib.Path) -> None:
    noi_dung = secrets.token_bytes(64)
    loi = kiem_chu_ky(pub, noi_dung, ky(khoa, mat_khau, noi_dung, tam))
    if loi:
        dung(f"chữ ký thử không đạt: {loi}")


def kiem_nguoi_chay() -> None:
    """Hai chế độ cất tay chỉ dành cho chủ dự án, ở terminal thật. Agent dùng chế độ kho."""
    if any(os.environ.get(b) for b in ("CLAUDECODE", "CLAUDE_CODE_ENTRYPOINT")):
        dung("chế độ này không chạy trong phiên agent; agent dùng `tsu-kho tao ... --kho-tao` (ADR-0006)")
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


def huy_ban_ro(tam: pathlib.Path) -> None:
    for f in tam.rglob("*"):
        if f.is_file():
            subprocess.run(["shred", "-u", str(f)], capture_output=True)
            with contextlib.suppress(OSError):  # còn sót thì `phai_het_ban_ro` báo, khối dọn cuối vẫn chạy tiếp
                f.unlink(missing_ok=True)


def phai_het_ban_ro(tam: pathlib.Path) -> None:
    huy_ban_ro(tam)
    if any(f.is_file() for f in tam.rglob("*")):
        dung(f"không huỷ được hết bản rõ trong {tam}")


def tao_khoa(tam: pathlib.Path) -> tuple[bytes, str]:
    """Sinh khoá, ký thử; trả gói JSON (bản rõ, chỉ ở bộ nhớ) và khoá công khai."""
    khoa = tam / "updater.key"
    mat_khau = secrets.token_urlsafe(32)
    sinh_khoa(khoa, mat_khau)
    pub = pathlib.Path(f"{khoa}.pub").read_text().strip()
    ky_thu(khoa, mat_khau, pub, tam)
    return json.dumps({"key": khoa.read_text(), "password": mat_khau, "public_key": pub}).encode(), pub


def giai_ma(tep: pathlib.Path, dt: str) -> bytes:
    return chay("age", "-d", "-i", "-", str(tep), input=(dt + "\n").encode()).stdout


def cat(dich: pathlib.Path, ma: bytes, goi: bytes, dt: str) -> None:
    with open(dich, "xb") as f:
        f.write(ma)
        f.flush()
        os.fsync(f.fileno())
    if giai_ma(dich, dt) != goi:
        dung(f"đọc lại {dich} không khớp")


def cat_tron(dich: pathlib.Path, ma: bytes, goi: bytes, dt: str) -> None:
    """Như `cat`, nhưng tên thật chỉ xuất hiện khi tệp đã ghi đủ và mở lại được: mất điện giữa chừng không để lại gói cụt."""
    tam = dich.with_name(f".{dich.name}.{secrets.token_hex(4)}.dang-ghi")
    try:
        cat(tam, ma, goi, dt)
        os.link(tam, dich)  # lỗi nếu đích đã có, không ghi đè
        d = os.open(dich.parent, os.O_RDONLY)
        os.fsync(d)
        os.close(d)
    finally:
        tam.unlink(missing_ok=True)


def secret_da_co() -> bool:
    co = chay("gh", "secret", "list", "-R", REPO, "--env", ENV, text=True).stdout
    return SECRET_KEY in co or SECRET_PW in co


def dat_secret(goi: bytes) -> None:
    d = json.loads(goi)
    for ten, gt in ((SECRET_KEY, d["key"]), (SECRET_PW, d["password"])):
        chay("gh", "secret", "set", ten, "-R", REPO, "--env", ENV, input=gt.encode())
    print(f"đã đặt hai secret hậu tố _2026B vào Environment {ENV}")


def bam(tep: pathlib.Path) -> str:
    return hashlib.sha256(tep.read_bytes()).hexdigest()


def tep_goi(thu_muc: pathlib.Path) -> list[pathlib.Path]:
    """Gói trong thư mục, kể cả tên trình duyệt thêm số như `... (1).age`."""
    goc = TEN_GOI.split(".")[0]
    return sorted(f for f in thu_muc.iterdir() if f.name.startswith(goc) and f.name.endswith(".age") and f.is_file())


def xoa_ban_sao(f: pathlib.Path, dau: str) -> None:
    """Chỉ xoá tệp giống hệt bản 1; so ngay trước khi xoá."""
    try:
        if bam(f) != dau:
            dung(f"{f} khác bản cất trên máy nên không xoá. Chuyển đi chỗ khác rồi chạy lại")
        f.unlink()
    except FileNotFoundError:
        pass
    except OSError as e:
        dung(f"không xoá được {f} ({e.strerror}): đóng chương trình đang mở tệp đó rồi chạy lại đúng lệnh này")


def cat_qua_tai_len(noi_1: pathlib.Path, thu_muc: pathlib.Path, dt: str, tam: pathlib.Path, hoi=input) -> tuple[bytes, str]:
    """Bản thứ hai ở kho ngoài máy. Trả (gói giải mã từ CHÍNH tệp tải về, khoá công khai). Dừng ở đâu cũng chạy lại được từ bản 1."""
    ban_1 = noi_1 / TEN_GOI
    la = [f for f in tep_goi(thu_muc) if not ban_1.exists() or bam(f) != bam(ban_1)]
    if la:
        dung(f"trong {thu_muc} có gói khác với bản cất trên máy: {', '.join(f.name for f in la)}. Chuyển đi chỗ khác rồi chạy lại; đừng xoá khi chưa rõ")
    if ban_1.exists():
        try:
            giai_ma(ban_1, dt)
        except SystemExit as e:
            if "bị ngắt" in str(e):
                raise
            dung(f"không mở được {ban_1}. Kiểm trước: danh tính `age` trong {AGE_ENV} có bị thay không. Nếu tệp hỏng thật: secret 2026B chưa đặt nên chưa bản phát hành nào dùng gói này: đổi tên tệp (đừng xoá) rồi chạy lại để sinh khoá mới")
        print(f"1/4 làm tiếp từ bản cất trên máy {ban_1}, không sinh khoá mới")
    else:
        goi, _ = tao_khoa(tam)
        cat_tron(ban_1, chay("age", "-r", chay("age-keygen", "-y", input=dt + "\n", text=True).stdout.strip(), input=goi).stdout, goi, dt)
        del goi
        phai_het_ban_ro(tam)
        print("1/4 đã sinh khoá, ký thử, cất bản 1 và giải mã lại được; bản rõ đã huỷ")
    dau = bam(ban_1)
    for f in tep_goi(thu_muc):  # bản giống hệt bản 1 còn sót từ lần chạy trước
        xoa_ban_sao(f, dau)
    tai_len = thu_muc / TEN_GOI
    print(f"Thư mục {thu_muc} KHÔNG được là thư mục tự đồng bộ với kho: script xoá tệp ở đây, bản trên kho sẽ mất theo.")
    f = open(tai_len, "xb")  # ngoài `try`: tệp có sẵn không phải của script thì không được xoá
    try:
        with f:
            f.write(ban_1.read_bytes())
        print(f"2/4 tải tệp này lên kho lưu trữ ngoài máy: {tai_len}")
        if hoi("Tải lên XONG thì gõ XONG: ").strip().upper() != "XONG":
            dung("chưa xác nhận đã tải lên; chạy lại đúng lệnh này để làm tiếp")
    except BaseException:
        try:
            tai_len.unlink(missing_ok=True)
        except OSError:
            print(f"Chưa xoá được {tai_len} (đã mã hoá), lần chạy sau sẽ dọn")
        raise
    xoa_ban_sao(tai_len, dau)  # tệp thấy ở bước sau chỉ có thể là tệp tải về
    if tep_goi(thu_muc):
        dung(f"còn gói trong {thu_muc} trước khi tải về; chạy lại đúng lệnh này")
    print(f"3/4 đã xoá bản vừa tải lên khỏi {thu_muc}. Giờ tải tệp đó VỀ LẠI từ kho, vào đúng thư mục này")
    for con in (2, 1, 0):
        hoi("Tải về xong thì bấm Enter: ")
        ve = tep_goi(thu_muc)
        if ve:
            break
        cau = f"chưa thấy tệp tải về trong {thu_muc}. Tên phải bắt đầu bằng {TEN_GOI.split('.')[0]} và kết thúc bằng .age"
        if not con:
            dung(f"{cau}; chạy lại đúng lệnh này để làm tiếp")
        print(cau)
    if any(bam(f) != dau for f in ve):
        dung("tệp tải về KHÁC bản cất trên máy, chưa đặt secret. Kiểm lại tệp trên kho, chuyển tệp vừa tải đi chỗ khác rồi chạy lại đúng lệnh này")
    goi = giai_ma(ve[0], dt)
    d = json.loads(goi)
    khoa = tam / "tai-ve.key"
    khoa.write_text(d["key"])
    ky_thu(khoa, d["password"], d["public_key"], tam)
    phai_het_ban_ro(tam)
    for f in ve:
        try:
            f.unlink()
        except OSError:
            print(f"Chưa xoá được {f} (đã mã hoá): xoá tay khi rảnh")
    print("4/4 tệp tải về khớp bản cất trên máy, giải mã và ký thử đạt")
    return goi, d["public_key"]


def gia_lap_nguoi_dung(thu_muc: pathlib.Path, kho: pathlib.Path):
    """--thu: đóng vai chủ dự án, tải lên `kho` rồi tải về với tên trình duyệt hay đặt."""
    def hoi(cau: str) -> str:
        if "Tải lên" in cau:
            shutil.copy(thu_muc / TEN_GOI, kho)
            return "XONG"
        shutil.copy(kho, thu_muc / TEN_GOI.replace(".age", " (1).age"))
        return ""
    return hoi


def thu_muc_kho(bien: str) -> pathlib.Path:
    """Thư mục tạm do `tsu-kho` mở; chỉ nhận khi nằm trong tmpfs, không ghi bản rõ thành tệp trên đĩa (swap thì ngoài tầm script)."""
    d = pathlib.Path(os.environ.get(bien) or "/khong-co")
    if not d.is_dir():
        dung(f"chế độ kho chỉ chạy bên trong `tsu-kho` (thiếu ${bien})")
    if chay("stat", "-f", "-c", "%T", str(d), text=True).stdout.strip() != "tmpfs":
        dung(f"${bien} không nằm trong RAM")
    return d


def dinh_danh_may() -> str:
    """`<tên máy>/<băm machine-id>`: đổi tên máy không biến máy này thành "máy khác"."""
    try:
        ma = pathlib.Path("/etc/machine-id").read_text().strip()
    except OSError:
        ma = ""
    if not ma:
        dung("không đọc được /etc/machine-id, không phân biệt được các máy")
    return f"{socket.gethostname()}/{hashlib.sha256(f'tsucwico-updater-2026b {ma}'.encode()).hexdigest()[:16]}"


def cung_may(a: str, b: str) -> bool:
    """Trùng tên hoặc trùng machine-id đều coi là một máy."""
    return any(x == y for x, y in zip(a.lower().split("/"), b.lower().split("/")))


def loi_bang_chung(may: str) -> bytes:
    return f"tsucwico-updater-2026b mo duoc o may {may}".encode()


def kho_tao(ra: pathlib.Path, tam: pathlib.Path) -> str:
    if secret_da_co():
        dung(f"secret 2026B đã có trong Environment {ENV} - không sinh khoá khác")
    if any(ra.iterdir()):
        dung("$KHO_RA không trống")
    goi, pub = tao_khoa(tam)
    (ra / TEN_TRONG_KHO).write_bytes(goi)
    return pub


def kho_mo(vao: pathlib.Path, tam: pathlib.Path) -> tuple[bytes, pathlib.Path]:
    """Đọc gói đã cất, ký thử bằng chính nó. Trả (gói, tệp khoá tạm)."""
    goi = (vao / TEN_TRONG_KHO).read_bytes()
    d = json.loads(goi)
    khoa = tam / "tu-kho.key"
    khoa.write_text(d["key"])
    ky_thu(khoa, d["password"], d["public_key"], tam)
    return goi, khoa


def kho_kiem(vao: pathlib.Path, tam: pathlib.Path, may: str) -> tuple[str, str]:
    goi, khoa = kho_mo(vao, tam)
    d = json.loads(goi)
    return d["public_key"], f"{may}:{ky(khoa, d['password'], loi_bang_chung(may), tam)}"


def kho_dat_secret(vao: pathlib.Path, tam: pathlib.Path, bang_chung: str, may_nay: str) -> str:
    may, _, chu_ky = bang_chung.partition(":")
    if not re.fullmatch(r"[^/\s]+/[0-9a-f]{16}", may) or not chu_ky:
        dung("bằng chứng phải có dạng <tên máy>/<mã máy>:<chữ ký>, chép nguyên dòng `--kho-kiem` in ra")
    if cung_may(may, may_nay):
        dung("bằng chứng là của chính máy này; cần máy KHÁC mở được bản cất")
    goi, _ = kho_mo(vao, tam)
    pub = json.loads(goi)["public_key"]
    loi = kiem_chu_ky(pub, loi_bang_chung(may), chu_ky)
    if loi:
        dung(f"bằng chứng của máy {may} không đạt: {loi}")
    if secret_da_co():
        dung(f"secret 2026B đã có trong Environment {ENV} - không ghi đè")
    dat_secret(goi)
    return pub


def chay_kho(a: argparse.Namespace) -> int:
    d = thu_muc_kho("KHO_RA" if a.kho_tao else "KHO_VAO")
    may = dinh_danh_may()
    # Trong $KHO_VAO thì `tsu-kho` tự dọn cả khi bị giết. $KHO_RA thì không được: kho cất mọi tệp nằm trong đó.
    tam = pathlib.Path(tempfile.mkdtemp(dir="/dev/shm" if a.kho_tao else d))
    bang_chung = ""
    try:
        if a.kho_tao:
            pub = kho_tao(d, tam)
        elif a.kho_kiem:
            pub, bang_chung = kho_kiem(d, tam, may)
        else:
            pub = kho_dat_secret(d, tam, a.kho_dat_secret, may)
    finally:
        for tin_hieu in (signal.SIGHUP, signal.SIGTERM, signal.SIGINT):
            signal.signal(tin_hieu, signal.SIG_IGN)
        huy_ban_ro(tam)
        shutil.rmtree(tam, ignore_errors=True)
    if bang_chung:
        print("Mở được bản cất và ký thử đạt. Bằng chứng (không bí mật), chép nguyên dòng:")
        print(bang_chung)
    if a.kho_dat_secret is not None:
        print("KHOÁ CÔNG KHAI (điền vào plugins.updater.pubkey):")
    else:
        print("Khoá công khai, CHƯA điền vào app (chờ --kho-dat-secret đạt):")
    print(pub)
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    nhom = ap.add_mutually_exclusive_group()
    nhom.add_argument("--ban-cat-2", type=pathlib.Path, help="thư mục cất bản mã hoá thứ hai, trên ổ KHÁC ổ chứa $HOME")
    nhom.add_argument("--ban-cat-2-tai-len", type=pathlib.Path, metavar="THƯ_MỤC",
                      help="cất bản thứ hai ở kho lưu trữ ngoài máy: tải lên từ thư mục này rồi tải về lại đây để kiểm; KHÔNG dùng thư mục tự đồng bộ với kho")
    nhom.add_argument("--kho-tao", action="store_true", help="bên trong `tsu-kho tao`: sinh khoá, ký thử, giao cho kho cất")
    nhom.add_argument("--kho-kiem", action="store_true", help="bên trong `tsu-kho chay` ở máy khác: mở bản cất, ký thử, in bằng chứng")
    nhom.add_argument("--kho-dat-secret", metavar="BẰNG_CHỨNG", help="bên trong `tsu-kho chay`: kiểm bằng chứng của máy khác rồi đặt secret")
    ap.add_argument("--thu", action="store_true", help="chạy thử với khoá bỏ đi")
    a = ap.parse_args()
    for tin_hieu in (signal.SIGHUP, signal.SIGTERM):  # đóng terminal cũng phải chạy khối dọn ở `finally`
        signal.signal(tin_hieu, lambda *_: sys.exit("DỪNG: bị ngắt"))
    kho = a.kho_tao or a.kho_kiem or a.kho_dat_secret is not None
    if kho and a.thu:
        dung("--thu không dùng với chế độ kho")
    for ct in ("npx", "shred") + (() if a.kho_kiem else ("gh",)) + (() if kho else ("age", "age-keygen")):
        shutil.which(ct) or dung(f"thiếu {ct}")

    os.umask(0o077)
    if kho:
        return chay_kho(a)
    tam = pathlib.Path(tempfile.mkdtemp())
    try:
        tai_len = a.ban_cat_2_tai_len
        if a.thu:
            dt = [d for d in chay("age-keygen", text=True).stdout.splitlines() if d.startswith("AGE-SECRET-KEY-")][0]
            noi = [tam / "noi1", tam / "noi2"]
            for n in noi:
                n.mkdir()
        else:
            kiem_nguoi_chay()
            thu_muc = tai_len or a.ban_cat_2
            if not thu_muc or not thu_muc.is_dir():
                dung("cần --ban-cat-2 <thư mục đang có trên ổ khác> hoặc --ban-cat-2-tai-len <thư mục tải về đang có>")
            if not tai_len:
                kiem_noi_2(thu_muc)
            dt = danh_tinh()
            NOI_1.mkdir(mode=0o700, parents=True, exist_ok=True)
            if tai_len and thu_muc.resolve() == NOI_1.resolve():
                dung("--ban-cat-2-tai-len trùng nơi cất bản 1")
            noi = [NOI_1, thu_muc]
            if secret_da_co():
                dung(f"secret 2026B đã có trong Environment {ENV} - không ghi đè")

        if tai_len:
            ro = tam / "ro"
            ro.mkdir()
            goi, pub = cat_qua_tai_len(noi[0], noi[1], dt, ro, gia_lap_nguoi_dung(noi[1], tam / "kho") if a.thu else input)
        else:
            for n in noi:
                if (n / TEN_GOI).exists():
                    dung(f"đã có {n / TEN_GOI} - không ghi đè. Lần trước dừng giữa chừng và secret 2026B CHƯA đặt thì đổi tên tệp này rồi chạy lại; đừng xoá")
            goi, pub = tao_khoa(tam)
            print("1/3 đã sinh khoá, ký thử và tự kiểm đạt")
            nguoi_nhan = chay("age-keygen", "-y", input=dt + "\n", text=True).stdout.strip()
            ma = chay("age", "-r", nguoi_nhan, input=goi).stdout
            for n in noi:
                cat(n / TEN_GOI, ma, goi, dt)
            print("2/3 đã cất và giải mã lại được cả hai bản mã hoá")

        if a.thu:
            print("Bỏ qua bước cuối (--thu): không đặt secret")
        else:
            if tai_len and secret_da_co():  # chờ người dùng có thể lâu
                dung(f"secret 2026B vừa xuất hiện trong Environment {ENV} - không ghi đè")
            dat_secret(goi)
            if tai_len:
                print(f"Mở kho ngoài máy, xem lần cuối tệp {TEN_GOI} vẫn còn ở đó.")
            else:
                print("Rút USB an toàn: bấm Eject trong Windows trước khi rút.")
            print("Cất thêm danh tính `age` ở nơi ngoài máy này nếu chưa có.")
    finally:
        for tin_hieu in (signal.SIGHUP, signal.SIGTERM, signal.SIGINT):  # đã vào khối dọn thì không cho ngắt giữa chừng
            signal.signal(tin_hieu, signal.SIG_IGN)
        huy_ban_ro(tam)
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
