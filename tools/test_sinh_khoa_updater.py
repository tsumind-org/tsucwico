#!/usr/bin/env python3
"""Kiểm thử chế độ --ban-cat-2-tai-len của scripts/sinh-khoa-updater-2026b.py. Khoá, age, GitHub đều giả; không sinh khoá thật."""
import base64
import contextlib
import importlib.util
import io
import json
import pathlib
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
        self.so_khoa, self.secret, self.ro_luc_hoi = 0, {}, []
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
        self.assertIn("không thấy tệp tải về", str(e.exception))

    def test_goi_la_trong_thu_muc_thi_dung(self):
        (self.tm / VE).write_bytes(b"goi khac")
        with self.assertRaises(SystemExit):
            self.lam()
        self.assertEqual(self.so_khoa, 0)
        self.assertTrue((self.tm / VE).exists())

    def chinh(self, *a):
        with mock.patch.object(sys, "argv", ["x", *a]), mock.patch.object(sk, "NOI_1", self.noi1), mock.patch.object(sk, "kiem_nguoi_chay"), \
                mock.patch.object(sk, "danh_tinh", return_value="DT"), mock.patch("builtins.input", self.nguoi()), mock.patch.object(sk.signal, "signal"), \
                mock.patch.object(sk.shutil, "which", return_value="x"):
            return sk.main()

    def test_main_dat_secret_tu_ban_tai_ve(self):
        self.assertEqual(self.chinh("--ban-cat-2-tai-len", str(self.tm)), 0)
        self.assertEqual(self.secret[sk.SECRET_KEY], "KHOA-1")
        self.assertIn("PUB-1", self.ra.getvalue())
        with self.assertRaises(SystemExit):  # chạy lần nữa: không ghi đè secret
            self.chinh("--ban-cat-2-tai-len", str(self.tm))
        self.assertEqual(self.so_khoa, 1)

    def test_hai_che_do_loai_tru(self):
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            self.chinh("--ban-cat-2", "/tmp", "--ban-cat-2-tai-len", str(self.tm))

    def test_phien_agent_bi_tu_choi(self):
        with mock.patch.dict(sk.os.environ, {"CLAUDECODE": "1"}), self.assertRaises(SystemExit):
            sk.kiem_nguoi_chay()


if __name__ == "__main__":
    unittest.main()
