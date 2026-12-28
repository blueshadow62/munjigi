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
  <a href="README.vi.md">Tiếng Việt</a> ·
  <strong>Bahasa Indonesia</strong> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Munjigi (문지기 / Latchward)

> **Penjaga keamanan ringan untuk Windows & macOS bagi skill AI, plugin, dan server MCP (`.exe` / `.dmg`)**

**Munjigi** (Korea: 문지기, Inggris: Latchward) melindungi PC Anda dari injeksi prompt, pencurian kredensial (`.env`, kunci SSH, cookie), skrip tersamarkan, dan pembaruan berbahaya (*rug pull*) saat menggunakan skill AI (`SKILL.md`), plugin, dan server MCP — **tanpa perlu Python, Node, atau Docker**.

## Fitur Utama
1. **Pemindai Pra-Instalasi Tanpa Eksekusi**: Menganalisis tautan GitHub (repo/subfolder), perintah `npx`/`uvx`, dan folder lokal secara statis dengan proteksi SSRF, penguncian commit SHA, batas anti-ZIP-bomb, serta peringatan `export-ignore`/LFS.
2. **Mesin Aturan MIT ATR Bawaan**: 50 aturan YAML inti (`skill-compromise` / `tool-poisoning`) tertanam dalam biner Rust, deteksi karakter Unicode/Bidi tersembunyi (`[U+202E]`), dan tampilan teks polos aman (`<SafeTextView>`).
3. **Hook Pemblokiran Pra-Eksekusi (`munjigi-cli`, p95 ~49 ms)**: Hubungkan/putuskan satu klik untuk Claude Code, Codex, dan Cursor; memblokir pembacaan `.env`/SSH, `curl | bash`, `irm | iex`, dan PowerShell terenkode sebelum dijalankan.
4. **Penguncian Hash Seluruh Folder Skill**: Mendeteksi perubahan skrip pendamping meski `SKILL.md` tidak berubah.
5. **Karantina Aman 2 Langkah, Pemulihan & Hapus Permanen**: Karantina dengan pemulihan satu klik atau hapus permanen setelah konfirmasi ganda dan validasi jalur ketat.
6. **Audit & Penyamaran Kunci API Teks Polos + Cek Keamanan OS**: Pencadangan otomatis sebelum penyamaran atomik serta pemeriksaan Windows/macOS tanpa hak admin.
7. **Analisis Mendalam Opsional via CLI AI Langganan Anda**: 100% offline secara default; hanya memanggil Claude Code / Codex / Antigravity CLI (agy) lokal dalam mode baca-saja saat tombol ditekan.
8. **Ganti Instan 15 Bahasa Global**.

## Instalasi & Lisensi
- Unduh pemasang dari [GitHub Releases](../../../releases) dan verifikasi `SHA256SUMS`.
- Lisensi: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
