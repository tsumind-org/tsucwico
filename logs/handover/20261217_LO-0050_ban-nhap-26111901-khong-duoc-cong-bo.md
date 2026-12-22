# PHIẾU TRAO ĐỔI LIÊN DỰ ÁN - KHÔNG công bố bản nháp `v26.11.1901`, phải dựng bản mới từ `main`

- **Mã phiếu**: LO-0050
- **Từ**: tsumind-standards (phiên `XD-0077`) - **Đến**: tsucwico
- **Thời điểm**: 17/12/2026
- **Trạng thái**: MỞ
- **Ưu tiên / hạn**: chặn phát hành
- **AKB**: không

## 1. Bối cảnh

STATE (REL-TSU-1) và PLAN (mục ⏰ "Sau Publish `v26.11.1901`") còn hướng chủ dự án bấm Publish bản nháp dựng ngày 19/11/2026. Bản đó dựng từ
`686d935299`, kém `main` 74 commit và chưa có `crates/cwico-core/src/integrity/keys.rs`, tức chưa có phần kiểm bản kê (INT1), và cũng chưa có các
thay đổi sau đó. Updater là bắt buộc nên công bố là đẩy bản cũ này tới mọi máy.

## 2. Việc / đề xuất cụ thể

- [ ] Sửa REL-TSU-1 và các dòng liên quan ở STATE/PLAN: bản phát hành đầu tiên phải dựng mới từ `main`, số phiên bản mới.
- [ ] Ghi vào phần mô tả Release nháp "KHÔNG CÔNG BỐ - đã thay bằng bản mới". Xoá nháp hay không là việc của chủ dự án; thẻ `v26.11.1901` giữ nguyên.
- [ ] Làm lại các bước kiểm trên bản mới: VirusTotal, Windows Sandbox, nâng cấp từ 26.11.1002. Kết quả cũ không chuyển sang bản mới được.
- [ ] Sửa phiếu `HD-0029.tsucwico`: không còn chờ phát hành vì khoá cũ. Bản đã phát hành không ghim khoá bản kê nào, `main` chỉ ghim `2026b`.

## 3. Bằng chứng

- `gh release view v26.11.1901`: `isDraft=true`, `targetCommitish=686d935299…`.
- `git show 686d935299:crates/cwico-core/src/integrity/keys.rs` ⇒ không tồn tại ở commit đó; `git log --oneline 686d935299..origin/main | wc -l` ⇒ 74.

## 4. Bài học rút ra

- Release nháp để lâu phải so commit đích với `main` trước khi công bố; bước kiểm cũ chỉ có giá trị với đúng tệp đã kiểm.

## 6. Tiêu chí xong

- Không còn tài liệu nào của repo hướng dẫn công bố `v26.11.1901`.

## 7. Kết quả (phiên nhận điền)

- **Đã làm**:
- **Ngày**:
- **Ghi chú cho phiên gửi**:
