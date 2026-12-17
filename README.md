<div align="center">

<a href="https://tsumind.com">
  <img src="assets/brand/tsumind/tsumind-symbol-256.png" alt="TsuMIND" width="96" height="96">
</a>

<h1>TsuCwico</h1>

**Bộ công cụ rà quét và gỡ bỏ phần mềm Windows chuyên sâu**

Một sản phẩm của [TsuMIND](https://tsumind.com).

[![CI](https://github.com/tsumind-org/tsucwico/actions/workflows/ci.yml/badge.svg)](https://github.com/tsumind-org/tsucwico/actions/workflows/ci.yml)
[![Giấy phép: MIT](https://img.shields.io/badge/gi%E1%BA%A5y%20ph%C3%A9p-MIT-2482bd)](LICENSE)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/tsumind-org/tsucwico/badge)](https://securityscorecards.dev/viewer/?uri=github.com/tsumind-org/tsucwico)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16838/badge)](https://www.bestpractices.dev/projects/16838)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-ef6d18)](https://www.rust-lang.org)
[![Quy tắc an toàn](https://img.shields.io/badge/quy%20t%E1%BA%AFc%20an%20to%C3%A0n-58-2482bd)](data/safety-db.json)

[Website](https://cwico.tsumind.com) · [tsumind.com](https://tsumind.com) · [Bắt đầu](#bắt-đầu) · [Cơ chế an toàn](#cơ-chế-an-toàn)

</div>

---

## Công cụ này làm gì

Windows giấu phần mềm đã cài ở ít nhất sáu nơi khác nhau. TsuCwico đọc tất cả,
phân loại mọi thứ tìm được, và cho phép bạn gỡ những gì không cần - mà hệ điều
hành vẫn hoạt động bình thường.

| Lượt quét | Đọc những gì | API Win32 / WinRT |
|---|---|---|
| **Chương trình** | `DisplayName`, `DisplayVersion`, `Publisher`, `UninstallString`, `QuietUninstallString`, `InstallLocation`, `EstimatedSize`, `InstallDate` | `RegOpenKeyExW` trên `HKLM`/`HKCU` `…\Uninstall`, **cả hai** chế độ xem 64-bit và `WOW6432Node` |
| **UWP / AppX** | Tên gói đầy đủ, family name, nhà phát hành, kiến trúc, đường dẫn cài, cờ framework/hệ thống | `Windows.Management.Deployment.PackageManager` |
| **Gói nạp sẵn** | Các gói nằm trong image, tự cài lại cho mọi tài khoản mới | `FindProvisionedPackages` |
| **Dịch vụ** | Tên hiển thị, trạng thái, kiểu khởi động, `ImagePath` | `EnumServicesStatusExW`, `QueryServiceConfigW` |
| **Tác vụ lập lịch** | Đường dẫn đầy đủ, trạng thái bật/tắt, trạng thái chạy | COM `ITaskService` / `ITaskFolder` |
| **Khởi động cùng máy** | `Run`, `RunOnce` (cả hai hive, cả hai chế độ xem) và thư mục Startup | Registry + hệ thống tệp |

Quy trình gỡ bỏ gồm bốn bước cho mỗi mục:

1. **Tắt tiến trình** của phần mềm - `CreateToolhelp32Snapshot`, `OpenProcess`,
   `TerminateProcess`. Các tiến trình dùng chung (`svchost.exe`) và tiến trình
   trọng yếu khi khởi động không bao giờ bị đụng đến.
2. **Chạy trình gỡ chính thức của nhà phát hành**, ở chế độ im lặng. Ưu tiên
   `QuietUninstallString`; nếu không có thì suy ra cờ silent cho MSI, Inno Setup
   và NSIS - và chỉ ba loại đó.
3. **Gỡ gói** - `RemovePackageWithOptionsAsync` với `RemoveForAllUsers`, rồi
   `DeprovisionPackageForAllUsersAsync` để nó không quay lại với tài khoản mới.
4. **Xóa tận gốc** - thư mục và khóa Registry còn sót, mỗi đường dẫn đều phải
   qua bộ chặn an toàn trước.

---

## Hạng sản phẩm

**Hạng C - ngoại tuyến** theo chuẩn tài khoản TsuMIND
([`AUTH_AND_ACCOUNT.md`](.standards/docs/AUTH_AND_ACCOUNT.md) mục 1). Mọi
chức năng chạy không cần tài khoản, không cần máy chủ: không có màn hình đăng
nhập, không chức năng nào bị khóa sau đăng nhập. Yêu cầu mạng duy nhất là kiểm
tra bản cập nhật trên GitHub Releases lúc khởi động (xem
[Cập nhật tự động](#cập-nhật-tự-động)) - không gửi dữ liệu nào về máy, và mất
mạng thì phần mềm vẫn chạy bình thường.

---

## Giao diện

<div align="center">

<img src="docs/screenshots/scan-light-vi.png" alt="Kết quả quét thật một máy Windows 11: 631 mục, mỗi mục có mức an toàn và lý do, phân trang 10 mục" width="820">

*Mỗi dòng đều hiện mức phân loại và **lý do**. Người dùng đang cân nhắc gỡ
Microsoft Edge không phải rê chuột mới biết Windows dùng nó để xem trước PDF.*

<br>

<img src="docs/screenshots/plan-light-en.png" alt="Kế hoạch gỡ bỏ với các bước sao lưu và từng bước cho mỗi mục" width="820">

*Không có gì xảy ra trước khi bạn xem kế hoạch: điểm khôi phục và bản xuất
`.reg` chạy trước, rồi đến từng bước cụ thể cho mỗi mục - kèm những gì bộ máy
đã từ chối và lý do.*

<br>

<img src="docs/screenshots/caution-dark-vi.png" alt="Hộp thoại xác nhận riêng cho mục Cẩn trọng" width="820">

*Tích ô không phải là xác nhận. Mục `Cẩn trọng` và `Chưa rõ` sẽ mở hộp thoại
này, và đây là thứ duy nhất trong giao diện đặt cờ `confirmed` mà bộ máy yêu
cầu.*

<br>

<img src="docs/screenshots/tweaks-dark-vi.png" alt="Danh mục tinh chỉnh hệ thống" width="820">

*Mười hai bước cố định của script PowerShell cũ, nay thành 36 thay đổi chọn
riêng được - mỗi thay đổi có mức an toàn, đường hoàn tác và giải thích cái giá
phải trả.*

<br>

<img src="docs/screenshots/update-gate-vi.png" alt="Màn hình cập nhật bắt buộc" width="620">

*Phát hành một bản mới nghĩa là đẩy cập nhật bắt buộc. Không có nút bỏ qua,
không có "để sau" - chỉ có Cập nhật - vì người dùng chạy bản cũ đang dùng đánh
giá an toàn đã lỗi thời cho chính máy của họ. Nhưng nếu không kiểm tra được,
phần mềm vẫn chạy bình thường: sự cố server không được phép khóa toàn bộ người
dùng cùng lúc.*

<br>

<img src="docs/screenshots/about-light-en.png" alt="Bảng giới thiệu hiển thị số quy tắc an toàn" width="820">

*Mức bảo vệ thực sự đang được nạp, và nơi lưu các bản sao lưu để khôi phục.*

<img src="docs/screenshots/scan-dark-vi.png" alt="Cùng kết quả quét thật ở giao diện tối" width="820">

<sub>Màn hình danh sách phần mềm và tinh chỉnh chụp từ ứng dụng thật trên
Windows 11 Pro 25H2 (10/11/2026, không quyền quản trị, tìm thấy 631 mục). Các
màn kế hoạch, xác nhận, cập nhật và giới thiệu render từ fixture backend
(`MockBackend` của `cwico-core`) - chụp thật cần một lượt gỡ và quyền quản trị.</sub>

</div>

---

## Cơ chế an toàn

Sự cố tệ nhất của một công cụ debloat là chiếc máy không khởi động được. Có ba
lớp bảo vệ độc lập.

### 1. Phân loại - `data/safety-db.json`

Mỗi mục tìm thấy được đối chiếu với bộ **58 quy tắc**:

| Mức | Ý nghĩa | Số lượng | Ví dụ |
|---|---|---|---|
| **An toàn** | Không ảnh hưởng chức năng của Windows | 29 | OneDrive, Xbox, Candy Crush, Bing News, Skype, dịch vụ telemetry |
| **Cẩn trọng** | Gỡ được nhưng mất một tính năng phụ | 11 | Microsoft Edge, Camera, Photos, Media Player, Cortana, Microsoft Store |
| **Trọng yếu** | Gỡ sẽ hỏng khởi động, đăng nhập, bảo mật hoặc shell | 18 | Defender, File Explorer, Settings, RPC/DCOM/WMI, runtime VC++ và .NET, driver, cấp phép |
| *Chưa rõ* | Không khớp quy tắc nào | - | Mọi phần mềm bên thứ ba cơ sở dữ liệu chưa biết |

Mục không khớp quy tắc nào sẽ là **`Chưa rõ`, không bao giờ là `An toàn`** - cơ
sở dữ liệu mặc định về phía an toàn. Khi một mục khớp cả quy tắc `An toàn` lẫn
`Trọng yếu`, kết quả là `Trọng yếu`: mức nghiêm trọng thắng mức cụ thể.

### 2. Cổng lập kế hoạch - `RemovalPlan::build`

* Mục **Trọng yếu không thể đưa vào kế hoạch.** Không bằng cờ, không bằng xác
  nhận, không từ dòng lệnh. Hàm khởi tạo loại chúng ra và ghi rõ lý do; bộ máy
  kiểm tra lại bất biến này ngay trước khi thực thi.
* Mục **Cẩn trọng và Chưa rõ cần xác nhận riêng cho từng mục.** Thao tác chọn
  hàng loạt "chọn tất cả mục An toàn" không thể tạo ra xác nhận đó.
* Mọi thứ bị từ chối đều được báo lại kèm lý do. Không có gì bị bỏ qua âm thầm.

### 3. Bộ chặn xóa - `cwico_core::guard`

Từ chối thẳng: gốc ổ đĩa, `C:\Windows`, `System32`, `WinSxS`, `Program Files`,
`ProgramData`; thư mục gốc hồ sơ người dùng và dữ liệu cá nhân (`Documents`,
`Desktop`, `Downloads`, `OneDrive`); các thư mục chứa dùng chung (`AppData`,
`Packages`, `Temp`); mọi gốc hive Registry và cơ sở dữ liệu dịch vụ; và bất kỳ
đường dẫn nào còn `%BIẾN%` chưa mở rộng, có `..` hoặc ký tự đại diện.

Điểm phân biệt quan trọng: `C:\Users\tôi\OneDrive` là tệp đồng bộ của người
dùng - tuyệt đối không đụng; còn
`C:\Users\tôi\AppData\Local\Microsoft\OneDrive` là thư mục trạng thái của ứng
dụng - đúng là thứ cần dọn.

### Sao lưu và khôi phục

Trước bước gây thay đổi đầu tiên của mọi phiên chạy:

* **Điểm khôi phục hệ thống** qua `SRSetRestorePointW`. Nếu không tạo được,
  phiên chạy **bị hủy** thay vì tiếp tục mà không có bảo vệ - một cơ chế hoàn
  tác mà bạn không thực hiện được thì không phải là cơ chế hoàn tác.
* **Bản xuất `.reg`** của mọi khóa sẽ can thiệp, ở cả hai chế độ xem, kèm file
  `restore-registry.cmd` để nhập lại mà không cần công cụ này.
* **Nhật ký giao dịch** (JSON) ghi từng bước, kết quả và các đối tượng đã đụng.

Chi tiết đầy đủ: [SAFETY.md](docs/SAFETY.md).

---

## Bắt đầu

### Cài đặt

```powershell
winget install tsudev.cwico
```

Chạy với quyền Administrator. Không có quyền quản trị thì kết quả quét sẽ thiếu
và không gỡ được gì.

### Tự build

```bash
git clone https://github.com/tsumind-org/tsucwico
cd tsucwico

# Test bộ máy - chạy được trên mọi hệ điều hành
cargo test

# Kiểm tra kiểu cho tầng Windows ngay từ Linux/macOS
rustup target add x86_64-pc-windows-gnu
cargo check -p cwico-win --target x86_64-pc-windows-gnu

# Ứng dụng desktop (trên Windows)
npm --prefix ui install
cargo tauri dev
cargo tauri build          # -> bộ cài NSIS (bỏ MSI từ ADR-0004)
```

### Dòng lệnh

```bash
cwico info                                   # nền tảng, quyền, số quy tắc
cwico scan --safety safe                     # những gì an toàn để gỡ
cwico scan --json > inventory.json           # xuất dữ liệu để kiểm toán
cwico plan --safe-only --deep-clean          # xem trước điều sẽ xảy ra
cwico remove --name OneDrive --deep-clean --apply
```

Mọi thứ chỉ là chạy thử cho đến khi có `--apply`. `--name` khớp theo ranh giới
từ, nên `--name Edge` chọn *Microsoft Edge* chứ không chọn nhầm
*Acme Ledger Desktop*.

---

## Kiến trúc

```
tsucwico/
├── crates/
│   ├── cwico-core/          Lõi độc lập nền tảng, không gọi hệ điều hành
│   │   ├── model.rs           SoftwareItem, SafetyClass, Action
│   │   ├── safety.rs          Bộ phân loại
│   │   ├── plan.rs            Cổng lập kế hoạch ← mục Trọng yếu bị chặn ở đây
│   │   ├── guard.rs           Cổng xoá ← đường dẫn nguy hiểm bị chặn ở đây
│   │   ├── engine.rs          Bộ thực thi
│   │   ├── tweaks.rs          Danh mục tinh chỉnh
│   │   └── mock.rs            Backend giả cho CI trên mọi máy
│   ├── cwico-win/           Phần dành cho Windows
│   │   ├── registry.rs        RegKey (RAII), cả hai chế độ xem 32/64-bit
│   │   ├── appx.rs            WinRT PackageManager
│   │   ├── services.rs        Trình quản lý dịch vụ
│   │   ├── tasks.rs           Task Scheduler COM
│   │   ├── process.rs         Toolhelp32 + TerminateProcess
│   │   ├── restore.rs         SRSetRestorePointW
│   │   ├── regbackup.rs       Xuất .reg + script hoàn tác
│   │   ├── deepclean.rs       Xoá có cổng chặn
│   │   ├── cmdline.rs         Phân tích UninstallString (không phụ thuộc máy)
│   │   ├── naming.rs          Biến đổi tên gói/tác vụ (không phụ thuộc máy)
│   │   └── protected.rs       Danh sách tiến trình cấm đụng (không phụ thuộc máy)
│   └── cwico-cli/           Giao diện dòng lệnh
├── app/src-tauri/           Vỏ Tauri v2 - lớp IPC mỏng, không có logic
├── ui/                      React 19 + TypeScript + Tailwind 4
├── data/
│   ├── safety-db.json         58 quy tắc phân loại
│   └── tweaks.json            36 tinh chỉnh hệ thống
└── assets/brand/            Logo và bộ icon sinh ra
```

Mọi quyết định "thao tác này có an toàn không" nằm ở `cwico-core`, crate không gọi hệ điều hành nên chạy được toàn bộ
test trên CI Linux. `cwico-win` là bộ chuyển đổi, lớp Tauri chỉ vận chuyển: lỗi ở giao diện không thể khiến engine làm
việc nguy hiểm.

## Kiểm thử

```
cargo test
```

**218 tests.** Đáng chú ý nhất: chọn hết mọi dòng vẫn không gỡ được thành phần Trọng yếu; điểm khôi phục bắt buộc
mà lỗi thì dừng trước khi đụng vào bất cứ thứ gì; trình gỡ lỗi thì không chạy xoá tận gốc; bản kê phiên bản và gói cập
nhật sai chữ ký bị từ chối.

---

## Lộ trình

- [x] Rà quét Registry, AppX, gói nạp sẵn, dịch vụ, tác vụ lập lịch, khởi động cùng máy
- [x] Cơ sở dữ liệu an toàn với lớp Trọng yếu bị chặn cứng
- [x] Điểm khôi phục + hoàn tác `.reg` + nhật ký giao dịch
- [x] Xóa tận gốc có bộ chặn an toàn
- [x] Ứng dụng desktop (tiếng Việt)
- [x] CLI headless
- [x] Bộ cài NSIS (theo máy, nhóm Start Menu TsuMIND), đã build và kiểm chứng trên runner Windows
- [x] Manifest MSIX kèm ghi chú nộp Store
- [x] Manifest `winget` tự sinh khi phát hành

Đã sẵn sàng, chờ điều chỉ bạn cung cấp được:

- [ ] **Chạy thử trên Windows thật - phần gỡ bỏ.** Nửa chỉ-đọc đã chạy trên
      máy thật (Windows 11 Pro 25H2, 09/11/2026, không quyền quản trị):
      `cwico info` và `cwico scan` tìm 631 mục trong 2,6 giây, và lần quét thật
      đầu tiên đó lộ ra lỗi giao diện sập mà dữ liệu mẫu che mất - đã sửa, kèm
      kiểm thử hợp đồng. Chưa có gì thực sự gọi `SRSetRestorePointW`, trình gỡ
      cài đặt hay service control manager ở chế độ ghi. Bước tiếp: `cwico plan`
      với quyền quản trị - lệnh này vẫn không thay đổi gì.
- [ ] **Ký số.** Bộ cài chưa ký vẫn chạy được, nhưng SmartScreen sẽ cảnh báo ở
      lần mở đầu - ấn tượng không tốt với công cụ đòi quyền Administrator.
      Đặt `TAURI_SIGNING_PRIVATE_KEY` trong Environment `ky-updater`.
- [ ] **Nộp Microsoft Store.** Cần tài khoản Partner Center; manifest và ghi
      chú cho người duyệt nằm ở [`packaging/msix/`](packaging/msix/).
- [ ] **Đăng lên `winget`.** Cần một bản phát hành có tag, rồi gửi pull request
      sang `microsoft/winget-pkgs` kèm manifest đã sinh.

Việc thực sự còn ở tương lai:

- [ ] Port sang Linux (`cwico-linux`: liệt kê apt/dnf/flatpak/snap)
- [ ] Port sang macOS

Trait `PlatformBackend` chính là chỗ để các nền tảng khác cắm vào; bộ máy, mô
hình an toàn và toàn bộ giao diện vốn đã sẵn sàng đa nền tảng.

---

## Quy ước phiên bản

Phiên bản theo `VERSIONING.md` mục 2.2 của bộ quy ước tsumind (từ 19/11/2026):
`YY.M.DDNN`, thẻ git là `v` + phiên bản, tệp `tsucwico_{phiên bản}_windows-x64-...`.

| Tình huống | Thẻ | Semver trong manifest |
|---|---|---|
| Bản đầu tiên ngày 19/11/2026 | `v26.11.1901` | `26.11.1901` |
| Bản thứ hai cùng ngày | `v26.11.1902` | `26.11.1902` |
| Ngày 3/12/2026 | `v26.12.0301` | `26.12.301` |

Semver không cho số 0 ở đầu nên ngày 1-9 bỏ số 0 trong manifest (và tên tệp);
bộ cập nhật *so sánh* semver, phần patch = ngày × 100 + số thứ tự vẫn xếp đúng
thứ tự phát hành. Thẻ cũ (`tsudev-cwico-v26.11.10.2`...) giữ nguyên, vẫn đọc được.

Không bao giờ viết phiên bản bằng tay: `tools/version.py` giữ quy tắc này.

## Cập nhật tự động

Mỗi bản đã cài đặt sẽ kiểm tra bản mới khi khởi động. Nếu xác nhận có bản mới,
toàn bộ giao diện bị thay bằng màn hình chỉ có nút **Cập nhật** - không có
"để sau", không có cách bỏ qua.

Lý do: cơ sở dữ liệu an toàn quyết định phần mềm nào được phép gỡ. Khi một quy
tắc được sửa, bản sửa đi kèm phiên bản mới; người dùng chạy bản cũ đang dùng
đánh giá an toàn đã lỗi thời với quyền Administrator.

Tuy vậy, cổng chặn **chỉ đóng khi đã xác nhận** có bản mới. Lỗi mạng, DNS hỏng
hay GitHub sập thì phần mềm vẫn chạy bình thường kèm một dòng ghi chú nhỏ - vì
sự cố máy chủ không được phép khóa toàn bộ người dùng cùng lúc.

Gói cập nhật được ký; bản đã cài chỉ chấp nhận bản cập nhật ký bằng đúng khóa
đó. Chi tiết: [`SIGNING.md`](docs/SIGNING.md).

---

## Tài liệu

| | |
|---|---|
| [`SAFETY.md`](docs/SAFETY.md) | Cơ sở thiết kế của mọi lớp bảo vệ. Đọc trước khi sửa tầng an toàn. |
| [`RELEASING.md`](docs/RELEASING.md) | Quy trình phát hành. Publish là đẩy cập nhật bắt buộc tới mọi máy. |
| [`SIGNING.md`](docs/SIGNING.md) | Hai loại chữ ký hay bị nhầm lẫn. |
| [`CODE-SIGNING-POLICY.md`](docs/CODE-SIGNING-POLICY.md) | Vai trò nhóm, thứ gì được ký, và phần mềm thu thập gì - không gì cả. |
| [`sessions/STATE.md`](docs/sessions/STATE.md) | Dự án đang ở đâu và làm gì tiếp theo. |
| [`../CONTRIBUTING.md`](CONTRIBUTING.md) | Code nên đặt ở đâu, chạy kiểm tra thế nào. |
| [`../SECURITY.md`](SECURITY.md) | Thế nào là lỗi bảo mật ở đây. |

---

## Đóng góp cho cơ sở dữ liệu an toàn

`data/safety-db.json` là file có giá trị nhất trong kho mã này, và cũng dễ đóng
góp nhất. Một quy tắc trông như sau:

```json
{
  "id": "vendor.product",
  "class": "safe",
  "match": { "exact": ["tên sản phẩm"], "kinds": ["registry_uninstall"] },
  "reason": { "vi": "Lý do bằng tiếng Việt." },
  "processes": ["Product.exe"],
  "leftovers": {
    "paths": ["%LOCALAPPDATA%\\Vendor\\Product"],
    "registry": ["HKCU\\Software\\Vendor\\Product"]
  }
}
```

Bắt buộc có `reason` - đã có test kiểm tra. Hãy phân loại theo
hướng thận trọng: phân loại nhầm thành `Cẩn trọng` chỉ tốn của người dùng một
cú nhấp, còn phân loại nhầm thành `An toàn` khiến họ mất một tính năng mà họ
không hề đồng ý đánh đổi.

---

## Ủng hộ

TsuCwico miễn phí và sẽ luôn miễn phí. Nếu công cụ giúp ích cho bạn, có thể ủng
hộ TsuMIND tại **[tsumind.com/ung-ho](https://tsumind.com/ung-ho)** - tự nguyện,
100% tới nhà phát triển, không mở khóa tính năng nào. Hộp Giới thiệu trong app
trỏ về cùng trang đó; không bản phát hành nào chứa thông tin thanh toán.

## Tên gọi

Đến bản 26.11.1002 sản phẩm tên `tsudev-cwico`; nay là **TsuCwico** (repo
`tsumind-org/tsucwico`, nhãn phát hành `v*`; tới 26.11.1002 là `tsudev-cwico-v*`). Lệnh vẫn là `cwico`, mã
winget vẫn là `tsudev.cwico`, bản đã cài tự cập nhật tại chỗ. Chi tiết:
[ADR-0001](docs/adr/0001-ten-san-pham-tsu-cwico.md).

---

## Giấy phép

MIT © [TsuMIND](https://tsumind.com)

<div align="center">
<br>
<a href="https://tsumind.com">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/tsumind/tsumind-wordmark-240w.png">
    <img src="assets/brand/tsumind/tsumind-wordmark-light-240w.png" alt="TsuMIND" width="180">
  </picture>
</a>
</div>
