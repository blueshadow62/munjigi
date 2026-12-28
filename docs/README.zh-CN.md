<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <strong>简体中文</strong> ·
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

# 门吉奇 (Munjigi / Latchward)

> **面向 AI 技能、插件与 MCP 服务器的 Windows / macOS 轻量级安全卫士 (`.exe` / `.dmg`)**

**门吉奇**（韩语：문지기，英语：Latchward）是一款**无需 Python、Node 或 Docker 依赖**的原生桌面安全工具，用于保护个人电脑在使用 GitHub AI 技能（`SKILL.md`）、插件、MCP 服务器及 AI 编程助手（Claude Code、Codex、Cursor、Antigravity CLI (agy) 等）时的安全。

---

## 核心功能 (`v1.0.0-rc.1`)
1. **链接与安装命令预检（零执行）**：支持 GitHub 仓库/子目录链接、`npx`/`uvx` 命令及本地文件夹静态分析，内置 SSRF 防护、提交 SHA 锁定、ZIP 炸弹上限与 `.gitattributes` `export-ignore`/LFS 警告。
2. **内置 MIT ATR 规则引擎**：将 50 条核心 `skill-compromise` 与 `tool-poisoning` 规则编译进 Rust 二进制，检测隐藏 Unicode/Bidi 字符（`[U+202E]`），并以纯文本 `<SafeTextView>` 安全展示。
3. **执行前拦截钩子 (`munjigi-cli`, p95 ~49ms)**：一键接入/断开 Claude Code、Codex、Cursor，在执行前拦截 `.env`/SSH 密钥读取、`curl | bash`、`irm | iex` 及编码 PowerShell 命令。
4. **整目录哈希锁定（防 Rug Pull 篡改）**：锁定整个技能目录的 SHA-256 树哈希，附带脚本更新即可察觉。
5. **两步安全隔离、恢复与永久删除**：支持一键隔离与恢复，永久删除需二次确认并严格校验路径范围。
6. **明文 API 密钥检测与安全脱敏 + 系统安全检查**：自动备份原配置后原子脱敏，并检查 Windows（Defender/防火墙/UAC）或 macOS（Gatekeeper/FileVault）状态。
7. **可选本地订阅 AI 深度分析**：默认 100% 离线，仅在点击按钮时以只读模式调用本机 Claude Code / Codex / Antigravity CLI (agy)。
8. **8 种语言即时切换**：韩语、英语、日语、简体中文、繁体中文、西班牙语、法语、德语。

## 安装与许可
- 请前往 [GitHub Releases](../../../releases) 下载对应安装包，并使用 `SHA256SUMS` 校验哈希。
- 开源协议：**Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
