<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <strong>日本語</strong> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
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

# ムンジギ (Munjigi / Latchward)

> **AIスキル・プラグイン・MCPサーバー向け Windows / macOS 軽量セキュリティガード (`.exe` / `.dmg`)**

**ムンジギ**（韓国語: 문지기、英語: Latchward）は、個人PCでGitHub上のAIスキル（`SKILL.md`）、プラグイン、MCPサーバー、AIコーディングエージェント（Claude Code・Codex・Cursor・Antigravity CLI (agy)など）を利用する際の脅威（プロンプトインジェクション、`.env`/SSH鍵流出、難読化スクリプト、アップデート改ざん）を、**Python・Node・Docker不要の単一デスクトップアプリ**で防御します。

---

## 主な機能 (`v1.0.0-rc.1`)
1. **リンク・インストールコマンド事前検査（非実行）**: GitHub URL（リポジトリ・サブフォルダ）、`npx`/`uvx` コマンド、ローカルフォルダを実行せずに静的解析。SSRF対策・コミットSHA固定・ZIP爆弾対策・`export-ignore`/LFS警告を実装。
2. **MIT ATRルール内蔵エンジン**: `agent-threat-rules`（MIT）の主要50ルールをRustバイナリに内蔵。不可視Unicode/Bidi制御文字（`[U+202E]`等）を検出し、安全なプレーンテキスト表示（`<SafeTextView>`）でXSSを防止。
3. **実行前ブロックフック (`munjigi-cli`, p95 ~49ms)**: Claude Code・Codex・Cursorにワンクリック接続/解除。`.env`/SSH鍵読み取り、`curl | bash`、`irm | iex` 等を実行直前に遮断。
4. **フォルダ全体ハッシュ固定（Rug Pull対策）**: スキルフォルダ全体のSHA-256ツリーハッシュを承認固定し、同梱スクリプトの変更も検知。
5. **2段階安全隔離・復元・完全削除**: 隔離タブへの移動（ワンクリック復元可）および2次確認＋パス検証付きの完全削除。
6. **平文APIキー露出点検＆安全マスク + OSセキュリティ診断**: 設定ファイル内の平文キーを自動バックアップ後にマスク処理。Windows/macOSの非管理者セキュリティ状態を確認。
7. **契約中AI CLIによる詳細解析（任意機能）**: 標準は100%オフライン。ボタン押下時のみローカルのClaude Code / Codex / Antigravity CLI (agy)を読み取り専用で呼び出し。
8. **8言語即時切替**: 韓国語・英語・日本語・簡体字・繁体字・スペイン語・フランス語・ドイツ語に対応。

## インストール・ライセンス
- [GitHub Releases](../../../releases) から `.exe` / `.dmg` を取得し、`SHA256SUMS` で整合性を確認してください。
- ライセンス: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
