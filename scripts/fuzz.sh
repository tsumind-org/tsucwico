#!/usr/bin/env bash
# Chạy mọi đích fuzz lần lượt. Một đích lỗi vẫn chạy tiếp các đích còn lại, cuối cùng thoát khác 0.
# Dùng: scripts/fuzz.sh [giây mỗi đích = 60] [đích...]
set -uo pipefail
cd "$(dirname "$0")/.."
seconds="${1:-60}"
[[ "$seconds" =~ ^[0-9]+$ ]] || { echo "Số giây không hợp lệ: $seconds" >&2; exit 2; }
shift || true
toolchain="${FUZZ_TOOLCHAIN:-nightly-2026-12-02}"
target="${FUZZ_TARGET:-x86_64-unknown-linux-gnu}"
if (($#)); then targets=("$@"); else mapfile -t targets < <(cargo "+$toolchain" fuzz list); fi
((${#targets[@]})) || { echo 'Không có đích fuzz nào' >&2; exit 2; }
failed=()
for t in "${targets[@]}"; do
  echo "=== $t (${seconds}s) ==="
  # Thư mục đầu nhận ngữ liệu mới (không vào git); `seeds/` là ngữ liệu mồi trong git.
  mkdir -p "fuzz/corpus/$t"
  dirs=("$PWD/fuzz/corpus/$t")
  [[ -d "fuzz/seeds/$t" ]] && dirs+=("$PWD/fuzz/seeds/$t")
  cargo "+$toolchain" fuzz run --target "$target" "$t" "${dirs[@]}" -- -max_total_time="$seconds" -rss_limit_mb=4096 -timeout=30 -print_final_stats=1 ||
    failed+=("$t")
done
if ((${#failed[@]})); then
  echo "Đích lỗi: ${failed[*]} (đầu vào ở fuzz/artifacts/)" >&2
  exit 1
fi
echo "Đạt: ${#targets[@]} đích, 0 lỗi."
