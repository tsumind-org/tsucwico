#!/usr/bin/env python3
"""Kiểm thử chế độ --ban-cat-2-tai-len và chế độ kho của scripts/sinh-khoa-updater-2026b.py. Khoá, age, GitHub đều giả; không sinh khoá thật."""
import base64
import contextlib
import importlib.util
import io
import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
TEP = pathlib.Path(__file__).resolve().parent.parent / "scripts/sinh-khoa-updater-2026b.py"
spec = importlib.util.spec_from_file_location("sk", TEP)
sk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sk)
VE = sk.TEN_GOI.replace(".age", " (1).age")


class TestTaiLen(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        g = pathlib.Path(t.name)
        self.noi1, self.tm, self.tam, self.kho = g / "noi1", g / "tai", g / "tam", g / "kho.age"
        for d in (self.noi1, self.tm, self.tam):
            d.mkdir()
        self.so_khoa, self.secret, self.ro_luc_hoi, self.giai, self.ky_bang = 0, {}, [], [], []
        for ten, ham in (("chay", self.chay), ("sinh_khoa", self.sinh), ("ky_thu", self.ky)):
            p = mock.patch.object(sk, ten, ham)
            p.start()
            self.addCleanup(p.stop)
        ra = contextlib.redirect_stdout(io.StringIO())
        self.ra = ra.__enter__()
        self.addCleanup(ra.__exit__, None, None, None)

    def sinh(self, tep, mk):
        self.so_khoa += 1
        tep.write_text(f"KHOA-{self.so_khoa}")
        pathlib.Path(f"{tep}.pub").write_text(f"PUB-{self.so_khoa}")

    def ky(self, khoa, mk, pub, tam):
        self.ky_bang.append(khoa.name)
        if khoa.read_text().split("-")[1] != pub.split("-")[1]:
            sk.dung("chữ ký thử không đạt")

    def chay(self, *l, **kw):
        ra = b""
        if l[0] == "age-keygen":
            ra = "age1gia"
        elif l[:2] == ("age", "-r"):
            ra = b"MA:" + base64.b64encode(kw["input"])
        elif l[:2] == ("age", "-d"):
            d = pathlib.Path(l[-1]).read_bytes()
            self.giai.append(pathlib.Path(l[-1]))
            if not d.startswith(b"MA:"):
                sk.dung("age thoát 1")
            ra = base64.b64decode(d[3:])
        elif l[:3] == ("gh", "secret", "set"):
            self.secret[l[3]] = kw["input"].decode()
        elif l[:3] == ("gh", "secret", "list"):
            ra = "\n".join(self.secret)
        return subprocess.CompletedProcess(l, 0, ra, b"")

    def nguoi(self, tai_len="XONG", ve=lambda d: d, ngat=""):
        def hoi(cau):
            self.ro_luc_hoi.append([f for f in self.tam.rglob("*") if f.is_file()])
            if "Tải lên" in cau:
                if ngat == "len":
                    raise KeyboardInterrupt
                self.kho.write_bytes((self.tm / sk.TEN_GOI).read_bytes())
                return tai_len
            self.assertFalse((self.tm / sk.TEN_GOI).exists(), "bản tải lên phải bị xoá trước khi tải về")
            if ngat == "ve":
                raise KeyboardInterrupt
            d = ve(self.kho.read_bytes())
            if d is not None:
                (self.tm / VE).write_bytes(d)
            return ""
        return hoi

    def lam(self, **kw):
        return sk.cat_qua_tai_len(self.noi1, self.tm, "DT", self.tam, self.nguoi(**kw))

    def test_tron_ven(self):
        goi, pub = self.lam()
        self.assertEqual((json.loads(goi)["key"], pub), ("KHOA-1", "PUB-1"))
        self.assertEqual((self.giai[-1], self.ky_bang), (self.tm / VE, ["updater.key", "tai-ve.key"]))
        self.assertEqual(self.ro_luc_hoi, [[], []], "không còn bản rõ trên đĩa trong lúc chờ người dùng")
        self.assertEqual(list(self.tm.iterdir()), [])
        self.assertEqual([f for f in self.tam.rglob("*") if f.is_file()], [])
        self.assertNotIn("KHOA-1", self.ra.getvalue())
        self.assertNotIn(json.loads(goi)["password"], self.ra.getvalue())

    def test_tai_ve_sai_noi_dung(self):
        for sai in (b"hong", b"", b"MA:" + base64.b64encode(b"{}")):
            with self.subTest(sai=sai), self.assertRaises(SystemExit) as e:
                self.lam(ve=lambda _d, s=sai: s)
            self.assertIn("KHÁC", str(e.exception))
            (self.tm / VE).unlink()
        self.assertEqual(self.so_khoa, 1)

    def test_chua_tai_ve_roi_chay_tiep(self):
        with self.assertRaises(SystemExit):
            self.lam(ve=lambda _d: None)
        self.assertEqual(self.lam()[1], "PUB-1")
        self.assertEqual(self.so_khoa, 1)

    def test_chua_xac_nhan_tai_len(self):
        with self.assertRaises(SystemExit):
            self.lam(tai_len="")
        self.assertEqual(list(self.tm.iterdir()), [])

    def test_bi_ngat_roi_chay_tiep(self):
        for ngat in ("len", "ve"):
            with self.subTest(ngat=ngat), self.assertRaises(KeyboardInterrupt):
                self.lam(ngat=ngat)
            self.assertEqual(list(self.tm.iterdir()), [])
        self.assertEqual(self.lam()[1], "PUB-1")
        self.assertEqual(self.so_khoa, 1)

    def test_tep_tai_ve_cu_khong_duoc_tinh(self):
        self.lam()
        (self.tm / VE).write_bytes((self.noi1 / sk.TEN_GOI).read_bytes())  # sót từ lần trước
        with self.assertRaises(SystemExit) as e:
            self.lam(ve=lambda _d: None)
        self.assertIn("chưa thấy tệp tải về", str(e.exception))

    def test_goi_la_trong_thu_muc_thi_dung(self):
        (self.tm / VE).write_bytes(b"goi khac")
        with self.assertRaises(SystemExit):
            self.lam()
        self.assertEqual(self.so_khoa, 0)
        self.assertTrue((self.tm / VE).exists())

    def test_goi_la_xuat_hien_luc_sinh_khoa_khong_bi_xoa(self):
        goc = self.sinh

        def sinh(tep, mk):
            goc(tep, mk)
            (self.tm / VE).write_bytes(b"goi khac")
        with mock.patch.object(sk, "sinh_khoa", sinh), self.assertRaises(SystemExit):
            self.lam()
        self.assertEqual((self.tm / VE).read_bytes(), b"goi khac")

    def test_ban_1_ghi_do_khong_de_lai_goi_cut(self):
        with mock.patch.object(sk.os, "fsync", side_effect=OSError(28, "đầy đĩa")), self.assertRaises(OSError):
            self.lam()
        self.assertEqual(list(self.noi1.iterdir()), [])
        (self.noi1 / sk.TEN_GOI).write_bytes(b"cut")
        with self.assertRaises(SystemExit) as e:
            self.lam()
        self.assertIn("đổi tên", str(e.exception))
        self.assertEqual((self.noi1 / sk.TEN_GOI).read_bytes(), b"cut")

    def test_doc_lai_khong_khop_thi_dung(self):
        for co in ("--ban-cat-2", "--ban-cat-2-tai-len"):
            with mock.patch.object(sk, "giai_ma", return_value=b"khac"), self.assertRaises(SystemExit) as e:
                self.chinh(co, str(self.tm))
            self.assertIn("không khớp", str(e.exception))
            for d in (self.noi1, self.tm):
                (d / sk.TEN_GOI).unlink(missing_ok=True)
        self.assertEqual(self.secret, {})

    def test_cat_tron_khong_ghi_de(self):
        dich = self.noi1 / sk.TEN_GOI
        dich.write_bytes(b"cu")
        with self.assertRaises(FileExistsError):
            sk.cat_tron(dich, b"MA:" + base64.b64encode(b"g"), b"g", "DT")
        self.assertEqual((dich.read_bytes(), len(list(self.noi1.iterdir()))), (b"cu", 1))

    def test_bi_ngat_luc_mo_ban_1_khong_bao_hong(self):
        (self.noi1 / sk.TEN_GOI).write_bytes(b"MA:")
        with mock.patch.object(sk, "giai_ma", side_effect=SystemExit("DỪNG: bị ngắt")), self.assertRaises(SystemExit) as e:
            self.lam()
        self.assertEqual(str(e.exception), "DỪNG: bị ngắt")

    def test_con_goi_truoc_khi_tai_ve_thi_dung(self):
        goc = self.nguoi()

        def hoi(cau):
            (self.tm / VE).write_bytes((self.noi1 / sk.TEN_GOI).read_bytes())
            return goc(cau)
        with self.assertRaises(SystemExit) as e:
            sk.cat_qua_tai_len(self.noi1, self.tm, "DT", self.tam, hoi)
        self.assertIn("trước khi tải về", str(e.exception))

    def test_khong_huy_duoc_ban_ro_thi_dung(self):
        with mock.patch.object(sk, "huy_ban_ro"), self.assertRaises(SystemExit) as e:
            self.lam()
        self.assertIn("bản rõ", str(e.exception))
        self.assertEqual(self.ro_luc_hoi, [])

    def chinh(self, *a, hoi=None, noi2=None):
        kiem = mock.patch.object(sk, "kiem_noi_2", noi2 or mock.Mock())
        self.tam_main = self.tam / "main"
        self.tam_main.mkdir(exist_ok=True)
        with kiem, mock.patch.object(sk.tempfile, "mkdtemp", return_value=str(self.tam_main)), mock.patch.object(sys, "argv", ["x", *a]), mock.patch.object(sk, "NOI_1", self.noi1), mock.patch.object(sk, "kiem_nguoi_chay") as self.kiem_nguoi, \
                mock.patch.object(sk, "danh_tinh", return_value="DT"), mock.patch("builtins.input", hoi or self.nguoi()), mock.patch.object(sk.signal, "signal"), \
                mock.patch.object(sk.shutil, "which", return_value="x"):
            return sk.main()

    def test_main_dat_secret_tu_ban_tai_ve(self):
        self.assertEqual(self.chinh("--ban-cat-2-tai-len", str(self.tm)), 0)
        mk = json.loads(base64.b64decode((self.noi1 / sk.TEN_GOI).read_bytes()[3:]))["password"]
        self.assertEqual(self.secret, {sk.SECRET_KEY: "KHOA-1", sk.SECRET_PW: mk})
        self.assertFalse(self.tam_main.exists())
        self.kiem_nguoi.assert_called_once()
        self.assertIn("PUB-1", self.ra.getvalue())
        with self.assertRaises(SystemExit):  # chạy lần nữa: không ghi đè secret
            self.chinh("--ban-cat-2-tai-len", str(self.tm))
        self.assertEqual(self.so_khoa, 1)

    def test_main_secret_xuat_hien_luc_cho(self):
        goc = self.nguoi()

        def hoi(cau):
            self.secret[sk.SECRET_PW] = "cua-nguoi-khac"
            return goc(cau)
        with self.assertRaises(SystemExit):
            self.chinh("--ban-cat-2-tai-len", str(self.tm), hoi=hoi)
        self.assertEqual(self.secret, {sk.SECRET_PW: "cua-nguoi-khac"})

    def test_main_secret_da_co_thi_khong_sinh_khoa(self):
        self.secret[sk.SECRET_KEY] = "cu"
        for co in ("--ban-cat-2", "--ban-cat-2-tai-len"):
            with self.assertRaises(SystemExit):
                self.chinh(co, str(self.tm))
        self.assertEqual(self.so_khoa, 0)

    def test_main_trung_noi_cat_ban_1(self):
        with self.assertRaises(SystemExit) as e:
            self.chinh("--ban-cat-2-tai-len", str(self.noi1))
        self.assertIn("trùng", str(e.exception))

    def test_main_o_roi(self):
        noi2 = mock.Mock()
        self.assertEqual(self.chinh("--ban-cat-2", str(self.tm), noi2=noi2), 0)
        noi2.assert_called_once()
        self.kiem_nguoi.assert_called_once()
        hai = [(d / sk.TEN_GOI).read_bytes() for d in (self.noi1, self.tm)]
        self.assertEqual(hai[0], hai[1])
        self.assertEqual(self.secret[sk.SECRET_KEY], "KHOA-1")
        self.assertFalse(self.tam_main.exists())
        self.secret.clear()
        with self.assertRaises(SystemExit):  # gói đã có thì không ghi đè
            self.chinh("--ban-cat-2", str(self.tm))
        self.assertEqual((self.so_khoa, (self.tm / sk.TEN_GOI).read_bytes()), (1, hai[1]))

    @unittest.skipUnless(os.name == "posix" and shutil.which("shred"), "cần shred")
    def test_dong_terminal_van_don_ban_ro(self):
        ma = f"""
import importlib.util, pathlib, sys, time
s = importlib.util.spec_from_file_location("sk", {str(TEP)!r}); sk = importlib.util.module_from_spec(s); s.loader.exec_module(sk)
sk.shutil.which = lambda _x: "x"; sk.tempfile.mkdtemp = lambda: {str(self.tam)!r}
def chay(*l, **k):
    pathlib.Path({str(self.tam)!r}, "ro.key").write_text("x"); print("san sang", flush=True); time.sleep(30)
sk.chay = chay; sys.argv = ["x", "--thu"]; sk.main()
"""
        for tin_hieu in (signal.SIGHUP, signal.SIGTERM):
            self.tam.mkdir(exist_ok=True)
            p = subprocess.Popen([sys.executable, "-c", ma], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            p.stdout.readline()
            p.send_signal(tin_hieu)
            p.wait(10)
            p.stdout.close()
            self.assertFalse(self.tam.exists(), tin_hieu)

    def test_hai_che_do_loai_tru(self):
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            self.chinh("--ban-cat-2", "/tmp", "--ban-cat-2-tai-len", str(self.tm))

    def test_phien_agent_bi_tu_choi(self):
        with mock.patch.dict(sk.os.environ, {"CLAUDECODE": "1"}), self.assertRaises(SystemExit):
            sk.kiem_nguoi_chay()
MAY_A, MAY_B, MAY_C = (f"may-{c}/{c * 16}" for c in "abc")


class TestKho(unittest.TestCase):
    """Chữ ký giả: `<số khoá>|<nội dung>`; đủ để phân biệt sai khoá, sai máy, sai nội dung."""

    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.kho, self.tam = pathlib.Path(t.name) / "kho", pathlib.Path(t.name) / "tam"
        self.kho.mkdir()
        self.tam.mkdir()
        self.secret, self.he_tep = {}, "ext2/ext3"
        for ten, ham in (("chay", self.chay), ("sinh_khoa", self.sinh), ("ky", self.ky), ("kiem_chu_ky", self.kiem)):
            p = mock.patch.object(sk, ten, ham)
            p.start()
            self.addCleanup(p.stop)
        ra = contextlib.redirect_stdout(io.StringIO())
        self.ra = ra.__enter__()
        self.addCleanup(ra.__exit__, None, None, None)

    def sinh(self, tep, _mk):
        tep.write_text("KHOA-1")
        pathlib.Path(f"{tep}.pub").write_text("PUB-1")

    def ky(self, khoa, _mk, noi_dung, _tam):
        return f"{khoa.read_text().split('-')[1]}|{noi_dung.hex()}"

    def kiem(self, pub, noi_dung, chu_ky):
        return None if chu_ky == f"{pub.split('-')[1]}|{noi_dung.hex()}" else "sai chữ ký"

    def chay(self, *l, **kw):
        ra = ""
        if l[:3] == ("gh", "secret", "set"):
            self.secret[l[3]] = kw["input"].decode()
        elif l[:3] == ("gh", "secret", "list"):
            ra = "\n".join(self.secret)
        elif l[0] == "stat":
            ra = self.he_tep
        return subprocess.CompletedProcess(l, 0, ra, "")

    def test_tron_ven(self):
        self.assertEqual(sk.kho_tao(self.kho, self.tam), "PUB-1")
        self.assertEqual([f.name for f in self.kho.iterdir()], [sk.TEN_TRONG_KHO])
        self.assertEqual(self.secret, {}, "sinh khoá không được đặt secret")
        pub, bc = sk.kho_kiem(self.kho, self.tam, MAY_B)
        self.assertEqual(pub, "PUB-1")
        self.assertEqual(sk.kho_dat_secret(self.kho, self.tam, bc, MAY_A), "PUB-1")
        d = json.loads((self.kho / sk.TEN_TRONG_KHO).read_bytes())
        self.assertEqual(self.secret, {sk.SECRET_KEY: d["key"], sk.SECRET_PW: d["password"]})
        self.assertNotIn(d["password"], self.ra.getvalue() + bc)

    def test_bang_chung_khong_dat(self):
        sk.kho_tao(self.kho, self.tam)
        _, bc = sk.kho_kiem(self.kho, self.tam, MAY_B)
        chu_ky = bc.partition(":")[2]
        for sai in (f"{MAY_C}:{chu_ky}", f"{MAY_B}:", MAY_B, "", f"may-b:{chu_ky}", f"{MAY_B}:2|{chu_ky[2:]}"):
            with self.subTest(sai=sai), self.assertRaises(SystemExit) as e:
                sk.kho_dat_secret(self.kho, self.tam, sai, MAY_A)
            self.assertNotIn("chính máy này", str(e.exception))
        self.assertEqual(self.secret, {})

    def test_bang_chung_cua_chinh_may_nay(self):
        """Chữ ký đúng hoàn toàn, chỉ sai ở chỗ cùng máy: trùng tên, khác hoa thường, hoặc đã đổi tên máy."""
        sk.kho_tao(self.kho, self.tam)
        for may in (MAY_A, MAY_A.replace("may-a", "MAY-A"), MAY_A.replace("may-a", "ten-moi"), "may-a/" + "d" * 16):
            _, bc = sk.kho_kiem(self.kho, self.tam, may)
            with self.subTest(may=may), self.assertRaises(SystemExit) as e:
                sk.kho_dat_secret(self.kho, self.tam, bc, MAY_A)
            self.assertIn("chính máy này", str(e.exception))
        self.assertEqual(self.secret, {})

    def goi_main(self, *doi_so, may=MAY_A, bien=("KHO_RA", "KHO_VAO")):
        """Chạy `main()` thật; trả (thư mục cha của mỗi thư mục tạm, phần in ra)."""
        noi, goc = [], tempfile.mkdtemp

        def mk(*_a, **kw):
            noi.append((str(kw.get("dir")), goc(dir=self.kho.parent)))
            return noi[-1][1]
        ra = io.StringIO()
        cu = {t: signal.getsignal(t) for t in (signal.SIGHUP, signal.SIGTERM, signal.SIGINT)}
        try:
            with mock.patch.dict(os.environ, {b: str(self.kho) for b in bien}), mock.patch.object(sys, "argv", ["x", *doi_so]), \
                    mock.patch.object(sk.tempfile, "mkdtemp", mk), mock.patch.object(sk, "dinh_danh_may", lambda: may), \
                    mock.patch.object(sk.shutil, "which", lambda c: c), contextlib.redirect_stdout(ra):
                for b in {"KHO_RA", "KHO_VAO"} - set(bien):
                    os.environ.pop(b, None)
                self.assertEqual(sk.main(), 0)
        finally:
            for t, x in cu.items():
                signal.signal(t, x)
            for _, d in noi:
                self.assertFalse(os.path.exists(d), "thư mục tạm phải được dọn")
        return [n for n, _ in noi], ra.getvalue()

    def test_main_ba_che_do(self):
        self.he_tep = "tmpfs"
        noi, ra1 = self.goi_main("--kho-tao", bien=("KHO_RA",))
        self.assertEqual(noi, ["/dev/shm"])
        noi, ra2 = self.goi_main("--kho-kiem", may=MAY_B, bien=("KHO_VAO",))
        self.assertEqual(noi, [str(self.kho)])
        self.assertEqual(self.secret, {})
        bc = next(d for d in ra2.splitlines() if d.startswith(MAY_B))
        noi, ra3 = self.goi_main("--kho-dat-secret", bc, bien=("KHO_VAO",))
        self.assertEqual(noi, [str(self.kho)])
        self.assertEqual(len(self.secret), 2)
        for ra in (ra1, ra2):
            self.assertIn("CHƯA điền", ra)
        self.assertIn("điền vào plugins.updater.pubkey", ra3)
        d = json.loads((self.kho / sk.TEN_TRONG_KHO).read_bytes())
        for ra in (ra1, ra2, ra3):
            self.assertNotIn(d["password"], ra)
            self.assertNotIn(d["key"], ra)

    def test_main_tu_choi(self):
        self.he_tep = "tmpfs"
        for doi_so in (("--kho-tao", "--thu"), ("--kho-kiem", "--thu"), ("--kho-dat-secret", "x", "--thu"), ("--kho-dat-secret", "")):
            with self.subTest(doi_so=doi_so), self.assertRaises(SystemExit):
                self.goi_main(*doi_so)
        (self.kho / "la").write_text("x")
        with self.assertRaises(SystemExit) as e:
            self.goi_main("--kho-tao")
        self.assertIn("không trống", str(e.exception))
        self.assertEqual(self.secret, {})

    def test_dinh_danh_may_on_dinh(self):
        with mock.patch.object(sk.socket, "gethostname", lambda: "ten-1"):
            a = sk.dinh_danh_may()
        with mock.patch.object(sk.socket, "gethostname", lambda: "ten-2"):
            b = sk.dinh_danh_may()
        self.assertNotEqual(a, b)
        self.assertTrue(sk.cung_may(a, b))
        self.assertFalse(sk.cung_may(MAY_A, MAY_B))

    def test_secret_da_co(self):
        sk.kho_tao(self.kho, self.tam)
        _, bc = sk.kho_kiem(self.kho, self.tam, MAY_B)
        self.secret = {sk.SECRET_PW: "cu"}
        with self.assertRaises(SystemExit):
            sk.kho_dat_secret(self.kho, self.tam, bc, MAY_A)
        (self.kho / sk.TEN_TRONG_KHO).unlink()
        with self.assertRaises(SystemExit):
            sk.kho_tao(self.kho, self.tam)
        self.assertEqual((self.secret, list(self.kho.iterdir())), ({sk.SECRET_PW: "cu"}, []))

    def test_khoa_trong_kho_khong_khop(self):
        (self.kho / sk.TEN_TRONG_KHO).write_text(json.dumps({"key": "KHOA-2", "password": "x", "public_key": "PUB-1"}))
        with self.assertRaises(SystemExit):
            sk.kho_kiem(self.kho, self.tam, MAY_B)

    def test_chi_nhan_thu_muc_kho_trong_ram(self):
        with mock.patch.dict(os.environ):
            os.environ.pop("KHO_RA", None)
            with self.assertRaises(SystemExit):
                sk.thu_muc_kho("KHO_RA")
            os.environ["KHO_RA"] = str(self.kho)
            with self.assertRaises(SystemExit) as e:
                sk.thu_muc_kho("KHO_RA")
            self.assertIn("RAM", str(e.exception))


if __name__ == "__main__":
    unittest.main()
