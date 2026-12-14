#!/usr/bin/env bash
# Ký tệp bằng khoá updater Tauri khi khoá chỉ được lưu dạng mã hoá `age` (phiếu MH1/XK2, SECURITY_BASELINE 12.2).
#
#   bash scripts/ky-updater.sh <tệp> [<tệp>...]   # ghi <tệp>.sig cạnh mỗi tệp
#   bash scripts/ky-updater.sh --kiem             # ký thử một tệp mẫu + xác minh bằng pubkey trong tauri.conf.json
#
# - Khoá: ~/.tsudev-cwico/updater.key.age (mã hoá tới AGE_RECIPIENT). KHÔNG xoay khoá: các bản đã cài chỉ nhận chữ (TMNC-EXCEPTION: đường dẫn khoá trên máy giữ nguyên)
#   ký của đúng khoá này (CLAUDE.md, ADR-0001).
# - Danh tính age: AGE_IDENTITY trong ~/.config/tsumind/backup-age.env; mật khẩu khoá:
#   TAURI_SIGNING_PRIVATE_KEY_PASSWORD trong ~/.config/tsumind/tsucwico-updater.env. Cả hai nạp bằng `set -a; .`,
#   truyền qua biến môi trường / process substitution - không in, không vào tham số dòng lệnh.
# - Khoá giải mã tạm vào thư mục 700 (mktemp -d, ổ Linux); `trap` shred -u khi xong hoặc khi lỗi.
# - Bản phát hành thật vẫn ký ở CI (secret TAURI_SIGNING_PRIVATE_KEY); script này cho ký thủ công/kiểm chứng.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KEY_AGE="${CWICO_UPDATER_KEY_AGE:-$HOME/.tsudev-cwico/updater.key.age}"  # TMNC-EXCEPTION: đường dẫn khoá trên máy giữ nguyên
AGE_ENV="$HOME/.config/tsumind/backup-age.env"
PW_ENV="$HOME/.config/tsumind/tsucwico-updater.env"
TAURI_CLI="@tauri-apps/cli@2"

need() { command -v "$1" >/dev/null || { echo "thiếu $1" >&2; exit 2; }; }
need age
need npx
need shred
[ -f "$KEY_AGE" ] || { echo "không thấy $KEY_AGE" >&2; exit 2; }
for f in "$AGE_ENV" "$PW_ENV"; do
  [ -f "$f" ] || { echo "không thấy $f" >&2; exit 2; }
  [ "$(stat -c %a "$f")" = 600 ] || { echo "$f phải quyền 600" >&2; exit 2; }
done

set -a
# shellcheck disable=SC1090
. "$AGE_ENV"
# shellcheck disable=SC1090
. "$PW_ENV"
set +a
[ -n "${AGE_IDENTITY:-}" ] || { echo "AGE_IDENTITY trống trong $AGE_ENV" >&2; exit 2; }
[ -n "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" ] || { echo "TAURI_SIGNING_PRIVATE_KEY_PASSWORD trống trong $PW_ENV" >&2; exit 2; }

umask 077
TMP="$(mktemp -d)"
chmod 700 "$TMP"
cleanup() {
  find "$TMP" -type f -exec shred -u {} + 2>/dev/null || true
  rm -rf "$TMP"
}
trap cleanup EXIT INT TERM

age -d -i <(printf '%s\n' "$AGE_IDENTITY") -o "$TMP/updater.key" "$KEY_AGE"
unset AGE_IDENTITY

sign() {
  TAURI_SIGNING_PRIVATE_KEY_PATH="$TMP/updater.key" \
    npx --yes "$TAURI_CLI" signer sign "$1" >/dev/null
  [ -s "$1.sig" ] || { echo "không tạo được $1.sig" >&2; exit 1; }
  echo "đã ký: $1.sig"
}

if [ "${1:-}" = "--kiem" ]; then
  mkdir -m 700 "$TMP/mau"
  printf 'tsucwico ky-updater --kiem %s\n' "$(date -u +%FT%TZ)" > "$TMP/mau/mau.bin"
  sign "$TMP/mau/mau.bin"
  # Xác minh theo pubkey NHÚNG trong app (tauri.conf.json) - đúng điều bản đã cài sẽ kiểm.
  PY="${CWICO_VERIFY_PYTHON:-python3}"
  "$PY" "$ROOT/tools/verify_update_signature.py" "$TMP/mau"
  exit 0
fi

[ $# -gt 0 ] || { echo "dùng: $0 <tệp>... | --kiem" >&2; exit 2; }
for f in "$@"; do sign "$f"; done
