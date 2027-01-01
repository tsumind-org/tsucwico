#!/usr/bin/env python3
"""thay-doi.py - mỗi PR ghi một mẩu thay đổi riêng, số phiên bản và CHANGELOG chỉ ghi lúc phát hành.

Nhiều máy cùng làm một repo thì VERSION, CHANGELOG.md, MANIFEST.sha256 là nơi đụng nhau nhiều nhất. Mẩu nằm ở `changes/<tên>.md`,
mỗi nhánh một tệp nên không bao giờ xung đột.

  thay-doi.py moi --muc minor "Mô tả một dòng" ["Dòng nữa"]   tạo changes/<nhánh>.md cho nhánh đang đứng
  thay-doi.py kiem                                            mọi mẩu đúng khuôn; in mức nâng của bản kế
  thay-doi.py kiem --goc origin/main                          thêm: PR có mẩu khi cần, không tự sửa VERSION hay CHANGELOG.md
  thay-doi.py gom --xem | --ghi                               (bộ quy ước) gom mẩu thành bản kế, xoá mẩu đã gom

Khuôn mẩu: dòng đầu `muc: patch|minor|major`, một dòng trống, rồi các dòng `- ...`. Mức major phải có dòng `### Hướng dẫn nâng cấp`.
Tài liệu cần ghi số của bản chưa phát hành thì viết chữ v liền với @BAN_KE@; `gom --ghi` thay bằng số thật.
Sản phẩm dùng phiên bản theo ngày: không dùng `gom`, `nang-phien-ban.py` tự gom mẩu.
Mã thoát: 0 đạt, 1 sai, 3 không có mẩu nào để gom.
"""
import argparse
import datetime as dt
import pathlib
import re
import subprocess
import sys

MUC = ("patch", "minor", "major")
CHO = "v" + "@BAN_KE@"
SO_SACH = ("VERSION", "CHANGELOG.md", "MANIFEST.sha256")
# Chỉ đổi những nơi này thì không cần mẩu: không đi xuống repo con, người dùng không thấy.
MIEN = ("logs/", "changes/", ".github/", "proposals/", "exceptions/")
HUONG_DAN = "### Hướng dẫn nâng cấp"
BAN = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")


class Loi(Exception):
    pass


def git(*a):
    r = subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True)
    if r.returncode:
        raise Loi("git %s: %s" % (a[0], r.stderr.decode("utf-8", "replace").strip()[:200]))
    return r.stdout.decode("utf-8", "surrogateescape")


def chia_muc(than):
    """[(tiêu đề cấp 3 hoặc "", [dòng])]. Dòng `#` trong khối mã không phải tiêu đề."""
    ra, trong = [("", [])], False
    for d in than.split("\n"):
        if d.lstrip().startswith("```"):
            trong = not trong
        if not trong and d.startswith("### "):
            ra.append((d.rstrip(), []))
        else:
            ra[-1][1].append(d)
    return ra, trong


def doc_mau(ten, s, nhap=False):
    """(mức, thân). Ném Loi khi sai khuôn. `nhap`: mẩu vừa tạo, chưa điền hướng dẫn nâng cấp."""
    s = s.replace("\r\n", "\n")
    if "\r" in s:  # `gom` và CI sẽ ngắt dòng khác nhau, PR phát hành nào cũng trượt
        raise Loi("%s: có ký tự CR đơn lẻ, lưu lại với xuống dòng LF" % ten)
    dong = s.strip("\n").split("\n")
    m = re.fullmatch(r"muc:\s*(\w+)", dong[0].strip())
    if not m or m.group(1) not in MUC:
        raise Loi("%s: dòng đầu phải là `muc: patch`, `muc: minor` hoặc `muc: major`" % ten)
    than = "\n".join(dong[1:]).strip("\n")
    if not re.search(r"^- \S", than, re.M):
        raise Loi("%s: thiếu dòng `- ...` nói đã đổi gì" % ten)
    muc, ho = chia_muc(than)
    if ho:
        raise Loi("%s: khối mã chưa đóng" % ten)
    # Cấp 2 cấm cả trong khối mã: công cụ đọc CHANGELOG tách mục theo `^## `.
    if re.search(r"^## ", than, re.M) or re.search(r"^# ", re.sub(r"^\s*```.*?^\s*```", "", than, flags=re.M | re.S), re.M):
        raise Loi("%s: không dùng tiêu đề cấp 1, 2 (làm hỏng mục của CHANGELOG)" % ten)
    if re.search(r"^(<{7}|={7}|>{7})", than, re.M):
        raise Loi("%s: còn dấu xung đột của git" % ten)
    if m.group(1) == "major" and not nhap and not any(
            td == HUONG_DAN and re.search(r"^\s*(?:\d+\.|-)?[ \t]*[^\W\d_]", "\n".join(d), re.M) for td, d in muc):
        raise Loi("%s: mức major phải có `%s` với bước cụ thể" % (ten, HUONG_DAN))
    return m.group(1), than


def doc_het(goc):
    """[(đường dẫn, mức, thân)] theo tên tệp. Tệp lạ trong changes/ là lỗi, không bỏ qua im lặng."""
    tm = goc / "changes"
    if not tm.is_dir():
        return []
    ra = []
    for p in sorted(tm.iterdir()):
        if p.name == "README.md":
            continue
        if p.is_symlink() or not p.is_file() or p.suffix != ".md":
            raise Loi("changes/%s: chỉ nhận tệp .md thường, không thư mục con" % p.name)
        try:
            ra.append((p, *doc_mau("changes/" + p.name, p.read_bytes().decode("utf-8"))))
        except UnicodeDecodeError:
            raise Loi("changes/%s: không phải UTF-8" % p.name)
    return ra


def ban_ke(cu, cac_muc):
    m = BAN.match(cu)
    if not m:
        raise Loi("VERSION không phải dạng X.Y.Z")
    a, b, c = map(int, m.groups())
    cao = max(cac_muc, key=MUC.index)
    return {"major": (a + 1, 0, 0), "minor": (a, b + 1, 0), "patch": (a, b, c + 1)}[cao]


def than_gop(mau):
    """Ghép thân các mẩu: phần không tiêu đề trước, rồi từng tiêu đề (cùng tên thì gộp), hướng dẫn nâng cấp cuối cùng."""
    nhom = {"": []}
    for _, _, than in mau:
        for td, d in chia_muc(than)[0]:
            nhom.setdefault(td, []).append("\n".join(d).strip("\n"))
    cuoi = nhom.pop(HUONG_DAN, None)
    if cuoi:
        nhom[HUONG_DAN] = cuoi
    return "\n\n".join((td + "\n\n" if td else "") + "\n".join(x for x in d if x) for td, d in nhom.items() if any(d))


def xoa_mau(mau):
    for p, _, _ in mau:
        p.unlink()


def chen_nhat_ky(s, ban, nay, than):
    m = re.search(r"^## ", s, re.M)
    vt = m.start() if m else len(s)
    return s[:vt] + "## %s - %s\n\n%s\n\n" % (ban, nay.strftime("%d/%m/%Y"), than) + s[vt:]


def gom(goc, ghi, nay):
    mau = doc_het(goc)
    if not mau:
        print("Không có mẩu nào trong changes/: không có gì để phát hành.")
        return 3
    if ghi and git("status", "--porcelain").strip():
        raise Loi("cây làm việc chưa sạch")
    cu = (goc / "VERSION").read_text("utf-8").strip()
    ban = "%d.%d.%d" % ban_ke(cu, [m for _, m, _ in mau])
    print("%s -> %s, gom %d mẩu:" % (cu, ban, len(mau)))
    for p, muc, _ in mau:
        print("  %-5s %s" % (muc, p.name))
    than = than_gop(mau).replace(CHO, "v" + ban)
    sua = {}
    for t in git("ls-files", "-z").split("\0"):
        if not t or t.startswith("changes/") or t == "CHANGELOG.md":
            continue
        p = goc / t
        if p.is_symlink() or not p.is_file():
            continue
        b = p.read_bytes()
        if CHO.encode() in b:
            sua[p] = b.replace(CHO.encode(), ("v" + ban).encode())
            print("  điền số bản: %s" % t)
    cl = goc / "CHANGELOG.md"
    sua[cl] = chen_nhat_ky(cl.read_bytes().decode("utf-8"), ban, nay, than).encode()
    sua[goc / "VERSION"] = (ban + "\n").encode()
    if ghi:
        for p, b in sua.items():
            p.write_bytes(b)
        xoa_mau(mau)
        print("Đã ghi. Chạy `bash scripts/make-manifest.sh`, cổng kiểm, rồi mở PR `chore(release): phát hành v%s`." % ban)
    return 0


def mau_o(sha):
    """Mẩu ở một commit, cùng dạng với doc_het."""
    ra = []
    for t in sorted(git("ls-tree", "-r", "-z", "--name-only", sha, "changes/").split("\0")):
        if t and t != "changes/README.md":
            ra.append((t, *doc_mau(t, git("show", "%s:%s" % (sha, t)))))
    return ra


def kiem_phat_hanh(goc, chung, doi, mau):
    """PR đổi VERSION chỉ được là kết quả của `gom --ghi`, không kèm thay đổi nào khác (kể cả lách bằng cách nâng số)."""
    if mau:
        return ["PR sửa VERSION mà changes/ còn %d mẩu. PR thường chỉ thêm mẩu; PR phát hành gom hết bằng `gom --ghi`" % len(mau)]
    cho = mau_o(chung)
    if not cho:
        return ["PR sửa VERSION mà nhánh gốc không có mẩu nào để phát hành"]
    dung = "%d.%d.%d" % ban_ke(git("show", chung + ":VERSION").strip(), [m for _, m, _ in cho])
    thuc = (goc / "VERSION").read_text("utf-8").strip()
    loi = []
    if thuc != dung:
        loi.append("VERSION là %s, tính từ các mẩu phải là %s" % (thuc, dung))
    # Dựng lại đúng CHANGELOG mà `gom` phải ra, chỉ lấy ngày từ bản trong PR.
    cl = git("show", "HEAD:CHANGELOG.md")
    m = re.search(r"^## %s - (\d{2}/\d{2}/\d{4})$" % re.escape(dung), cl, re.M)
    try:
        nay = m and dt.datetime.strptime(m.group(1), "%d/%m/%Y").date()
    except ValueError:
        nay = None
    if not nay:
        loi.append("CHANGELOG.md thiếu mục `## %s - DD/MM/YYYY` có ngày hợp lệ" % dung)
    else:
        phai = chen_nhat_ky(git("show", chung + ":CHANGELOG.md"), dung, nay, than_gop(cho).replace(CHO, "v" + dung))
        if cl != phai:
            a, b = cl.split("\n"), phai.split("\n")
            k = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
            loi.append("CHANGELOG.md khác kết quả của `gom --ghi` từ dòng %d" % (k + 1))
    for d in git("diff", "--raw", "--no-renames", "-z", chung, "HEAD").split("\0"):
        if d.startswith(":") and d.split()[4] in ("M", "T") and d[1:7] != d[8:14]:
            loi.append("PR phát hành không đổi quyền hay kiểu tệp (%s -> %s)" % (d[1:7], d[8:14]))
    for t, kieu in sorted(doi.items()):
        if t in SO_SACH or t.startswith("logs/") or (kieu == "D" and t.startswith("changes/") and t != "changes/README.md"):
            continue
        cu = git("show", "%s:%s" % (chung, t)) if kieu == "M" else None
        if cu is None or git("show", "HEAD:" + t) != cu.replace(CHO, "v" + dung):
            loi.append("PR phát hành không kèm thay đổi khác: %s" % t)
    return loi


def kiem_pr(goc, nhanh_goc, mau):
    """Lỗi của PR so với gốc chung."""
    chung = git("merge-base", nhanh_goc, "HEAD").strip()
    doi = {}
    for d in git("diff", "--name-status", "--no-renames", "-z", chung, "HEAD").split("\0\0"):
        phan = d.split("\0")
        for i in range(0, len(phan) - 1, 2):
            doi[phan[i + 1]] = phan[i]
    if "VERSION" in doi:
        return kiem_phat_hanh(goc, chung, doi, mau)
    loi = []
    if "MANIFEST.sha256" in doi:
        loi.append("PR thường không sửa MANIFEST.sha256: sinh lúc phát hành")
    if "CHANGELOG.md" in doi:
        # Sửa chữ trong mục cũ thì được; thêm, bớt mục là việc của PR phát hành.
        muc = re.compile(r"^## .*$", re.M)
        cl = goc / "CHANGELOG.md"
        if muc.findall(cl.read_text("utf-8") if cl.is_file() else "") != muc.findall(git("show", chung + ":CHANGELOG.md")):
            loi.append("PR thường không thêm, bớt mục của CHANGELOG.md: ghi vào mẩu")
    la_mau = {t: k for t, k in doi.items() if t.startswith("changes/") and t != "changes/README.md"}
    can = [t for t in doi if not t.startswith(MIEN) and t not in SO_SACH]
    if can and "A" not in la_mau.values():
        loi.append("PR đổi %s%s mà chưa có mẩu: `python3 scripts/thay-doi.py moi --muc ... \"...\"`"
                   % (can[0], " và %d tệp khác" % (len(can) - 1) if len(can) > 1 else ""))
    dung = sorted(t for t, k in la_mau.items() if k != "A")
    if dung:
        loi.append("PR thường không được xoá hay sửa mẩu đã gộp: %s (cần nói thêm thì thêm mẩu mới)" % ", ".join(dung))
    return loi


def moi(goc, muc, dong):
    nhanh = git("branch", "--show-current").strip()
    if not nhanh or nhanh in ("main", "master"):
        raise Loi("đang ở %s: tách nhánh trước" % (nhanh or "HEAD rời"))
    ten = re.sub(r"[^a-z0-9]+", "-", nhanh.lower()).strip("-")
    p = goc / "changes" / (ten + ".md")
    if p.exists():
        raise Loi("đã có changes/%s: sửa tiếp tệp đó" % p.name)
    s = "muc: %s\n\n%s\n" % (muc, "\n".join("- " + d.strip() for d in dong))
    if muc == "major":
        s += "\n### Hướng dẫn nâng cấp\n\n1. \n"
    doc_mau(p.name, s, nhap=True)
    p.parent.mkdir(exist_ok=True)
    p.write_text(s, "utf-8")
    print("Đã tạo changes/%s" % p.name + (": điền các bước ở `%s`" % HUONG_DAN if muc == "major" else ""))
    return 0


def main(ts=None):
    ap = argparse.ArgumentParser(description="Mẩu thay đổi theo từng PR")
    con = ap.add_subparsers(dest="lenh", required=True)
    a = con.add_parser("moi")
    a.add_argument("--muc", choices=MUC, required=True)
    a.add_argument("dong", nargs="+")
    a = con.add_parser("kiem")
    a.add_argument("--goc")
    a = con.add_parser("gom")
    g = a.add_mutually_exclusive_group(required=True)
    g.add_argument("--xem", action="store_true")
    g.add_argument("--ghi", action="store_true")
    o = ap.parse_args(ts)
    try:
        goc = pathlib.Path(git("rev-parse", "--show-toplevel").rstrip("\n"))
        if o.lenh == "moi":
            return moi(goc, o.muc, o.dong)
        if o.lenh == "gom":
            return gom(goc, o.ghi, dt.datetime.now(dt.timezone(dt.timedelta(hours=7))).date())
        mau = doc_het(goc)
        loi = kiem_pr(goc, o.goc, mau) if o.goc else []
        for d in loi:
            print("TRƯỢT: " + d, file=sys.stderr)
        if not loi:
            print("Mẩu thay đổi: %d, mức bản kế: %s" % (len(mau), max((m for _, m, _ in mau), key=MUC.index) if mau else "không"))
        return 1 if loi else 0
    except (Loi, OSError, UnicodeDecodeError) as e:
        print("TRƯỢT: %s" % e, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
