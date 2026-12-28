<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <strong>繁體中文</strong> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português (BR)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# 門吉奇 (Munjigi / Latchward)

> **專為 AI 技能、外掛與 MCP 伺服器打造的 Windows / macOS 輕量級安全衛士 (`.exe` / `.dmg`)**

**門吉奇**（韓語：문지기，英語：Latchward）無需安裝 Python、Node 或 Docker，即可在個人電腦上防護來自 GitHub AI 技能（`SKILL.md`）、外掛、MCP 伺服器與 AI 開發代理（Claude Code、Codex、Cursor、Antigravity CLI (agy) 等）的資安威脅。

---

## 核心功能 (`v1.0.0-rc.1`)
1. **連結與安裝指令預檢（不執行程式碼）**：支援 GitHub 儲存庫/子資料夾網址、`npx`/`uvx` 指令與本機資料夾靜態分析，內建 SSRF 防護、Commit SHA 鎖定、ZIP 炸彈限制與 `.gitattributes` `export-ignore`/LFS 警告。
2. **內建 MIT ATR 規則引擎**：將 50 條核心 `skill-compromise` / `tool-poisoning` 規則編譯進 Rust 執行檔，偵測隱藏 Unicode/Bidi 字元（`[U+202E]`）並以純文字 `<SafeTextView>` 安全顯示。
3. **執行前攔截掛鉤 (`munjigi-cli`, p95 ~49ms)**：一鍵連接/解除 Claude Code、Codex、Cursor，在執行前攔截 `.env`/SSH 金鑰讀取、`curl | bash`、`irm | iex` 與編碼 PowerShell 指令。
4. **整個資料夾雜湊鎖定（防範 Rug Pull 竄改）**：鎖定整個技能目錄的 SHA-256 樹狀雜湊，附帶腳本變更即刻警示。
5. **兩步驟安全隔離、還原與永久刪除**：支援一鍵隔離與還原，永久刪除需二次確認並嚴格驗證路徑範圍。
6. **明文 API 金鑰檢查與安全遮罩 + 系統安全檢查**：自動備份原設定檔後進行原子遮罩，並檢查 Windows / macOS 基礎安全狀態。
7. **選用本機訂閱 AI 深度分析**：預設 100% 離線，僅在點擊按鈕時以唯讀模式呼叫本機 Claude Code / Codex / Antigravity CLI (agy)。
8. **8 種語言即時切換**：韓語、英語、日語、簡體中文、繁體中文、西班牙語、法語、德語。

## 安裝與授權
- 請至 [GitHub Releases](../../../releases) 下載安裝檔並透過 `SHA256SUMS` 驗證完整性。
- 授權條款：**Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
