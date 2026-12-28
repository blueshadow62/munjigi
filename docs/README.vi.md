<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português (BR)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <strong>Tiếng Việt</strong> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Munjigi (문지기 / Latchward)

> **Trình bảo vệ nhẹ cho Windows & macOS dành cho kỹ năng AI, plugin và máy chủ MCP (`.exe` / `.dmg`)**

**Munjigi** (tiếng Hàn: 문지기, tiếng Anh: Latchward) bảo vệ máy tính cá nhân khỏi tấn công chèn prompt, đánh cắp thông tin xác thực (`.env`, khóa SSH, cookie), mã script bị làm rối và bản cập nhật độc hại (*rug pull*) khi dùng kỹ năng AI (`SKILL.md`), plugin và MCP — **không cần cài Python, Node hay Docker**.

## Tính năng chính
1. **Quét liên kết & lệnh cài đặt trước khi cài (không thực thi)**: Phân tích tĩnh URL GitHub (kho hoặc thư mục con), lệnh `npx`/`uvx` và thư mục cục bộ; chống SSRF, ghim commit SHA, giới hạn chống bom ZIP và cảnh báo `export-ignore`/LFS.
2. **Động cơ quy tắc MIT ATR tích hợp**: 50 quy tắc YAML cốt lõi (`skill-compromise` / `tool-poisoning`) biên dịch sẵn trong Rust, phát hiện ký tự Unicode/Bidi ẩn (`[U+202E]`) và hiển thị văn bản thuần an toàn (`<SafeTextView>`).
3. **Hook chặn trước khi chạy (`munjigi-cli`, p95 ~49 ms)**: Bật/tắt một chạm cho Claude Code, Codex và Cursor; chặn đọc `.env`/SSH, `curl | bash`, `irm | iex` và PowerShell mã hóa trước khi thực thi.
4. **Ghim mã băm toàn bộ thư mục kỹ năng**: Phát hiện thay đổi ở mọi script đi kèm ngay cả khi `SKILL.md` không đổi.
5. **Cách ly an toàn 2 bước, khôi phục & xóa vĩnh viễn**: Cách ly và khôi phục một chạm, hoặc xóa vĩnh viễn sau xác nhận lần hai và kiểm tra đường dẫn nghiêm ngặt.
6. **Kiểm tra & ẩn khóa API văn bản thuần + kiểm tra bảo mật hệ điều hành**: Tự động sao lưu trước khi ẩn khóa và kiểm tra Windows/macOS không cần quyền quản trị.
7. **Phân tích sâu tùy chọn bằng CLI AI bạn đã đăng ký**: Mặc định 100% ngoại tuyến; chỉ gọi Claude Code / Codex / Antigravity CLI (agy) ở chế độ chỉ đọc khi bạn bấm nút.
8. **Chuyển đổi tức thì 15 ngôn ngữ**.

## Cài đặt & giấy phép
- Tải trình cài đặt tại [GitHub Releases](../../../releases) và kiểm tra `SHA256SUMS`.
- Giấy phép: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
