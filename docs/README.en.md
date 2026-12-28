<p align="center">
  <a href="../README.md">한국어</a> ·
  <strong>English</strong> ·
  <a href="README.ja.md">日本語</a> ·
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

# Latchward (문지기 / Munjigi)

> **Lightweight Windows & macOS Security Guard for AI Skills, Plugins & MCP Servers (`.exe` / `.dmg`)**

**Latchward** (Korean: **문지기**, international: **Munjigi**) protects your personal PC against prompt injection, credential theft (`.env`, SSH keys, browser cookies), obfuscated scripts, and rug-pull updates when installing or running AI skills (`SKILL.md`), plugins, and MCP servers—with **zero Python, Node, or Docker runtime dependencies**.

---

## Key Features (`v1.0.0-rc.1`)

1. **Zero-Execution Pre-Install Scanner (Links & Install Commands)**
   - Paste a GitHub repo URL, subfolder URL (`.../tree/main/skills/...`), `npx`/`uvx` command, or local folder path to inspect statically before installing.
   - Includes SSRF/path-traversal protection, commit SHA pinning, zip-bomb caps (15 MB compressed / 25 MB uncompressed / 500 files), and `.gitattributes` `export-ignore`/LFS warnings.
2. **Embedded MIT ATR Rule Engine + Offline Static Analyzer**
   - Compiles 50 core `skill-compromise` and `tool-poisoning` YAML rules from `Agent-Threat-Rule/agent-threat-rules` (MIT) directly into the native Rust binary.
   - Detects invisible Unicode & Bidi override characters (`[U+202E]`, `[U+200B]`) and renders all untrusted excerpts as strict plain text (`<SafeTextView>`, zero HTML/Markdown rendering).
3. **Pre-Execution Blocking Hook (`munjigi-cli`, p95 ~49 ms under Windows Defender)**
   - One-click connect/disconnect for **Claude Code**, **Codex**, **Cursor**, and **Antigravity CLI**. Latchward backs up Antigravity’s `~/.gemini/config/hooks.json` and changes only the `munjigi-guard` entry.
   - Blocks `.env`/SSH key reads, `curl | bash`, `irm | iex`, and encoded PowerShell commands before execution.
4. **Whole-Folder Hash Pinning (Rug Pull Defense)**
   - Pins the SHA-256 tree hash of the entire skill directory (catching bundled script edits even when `SKILL.md` is unchanged).
5. **Two-Step Safe Quarantine, Restore & Permanent Delete**
   - Quarantine suspicious skills/MCP entries to disable immediately with one-click restore, or permanently delete after secondary confirmation and strict path-escape validation.
6. **Plaintext Secret Exposure Audit & Safe Redaction + OS Posture Check**
   - Scans local AI config files for exposed API keys, backs up the original, and atomically replaces keys with `[REDACTED_BY_MUNJIGI]`.
   - Non-admin OS posture checks for Windows (Defender, Firewall, UAC, Startup items) and macOS (Gatekeeper, FileVault).
7. **Opt-In Local AI CLI Deep Analysis**
   - Default scanning is 100% offline. Only when you click the button, Latchward invokes your subscribed local Claude Code, Codex, or Antigravity CLI (agy) in strict read-only mode.
   - **AI chat** sends your question, a security summary of the current view and up to six recent messages to the selected AI, capped at 4,000 characters total. Known key formats are masked. Keep secrets out of chat. Find installation and login links under Logs & Settings.
8. **15 Languages with Instant Switching**
   - Korean (`문지기`), English (`Latchward`), Japanese (`ムンジギ`), Simplified Chinese (`门吉奇`), Traditional Chinese (`門吉奇`), Spanish, French, German, Brazilian Portuguese, Russian, Vietnamese, Indonesian, Italian, Polish and Turkish.

---

## Use as a Vibe-Coding Security Skill & Protocol

You can use this GitHub repository directly as an **AI Agent Skill (`skills/munjigi-security-audit`)** to embed the **Munjigi Security Protocol** and run automated security audits while vibe-coding web apps, mobile apps, or desktop programs.

### 1. Install the Skill
```bash
npx skills add blueshadow62/munjigi
```
Or point Claude Code, Codex, Cursor, or Antigravity CLI (agy) directly to `https://github.com/blueshadow62/munjigi` (`skills/munjigi-security-audit/SKILL.md`).

### 2. Two Modes
- **Protocol Mode (Build Secure-by-Design)**: Ask *"Build this web app following the Munjigi Security Protocol"* to enforce Zero-Trust UI/CSP, Fail-Safe handling, Secret Isolation & Atomic Writes, Path/SSRF/2-Step Delete Guards, and a Pre-Release Gate while coding.
- **Audit Mode (Security Inspection)**: Ask *"Run a Munjigi security audit on this project (or GitHub URL)"* to execute `munjigi-cli scan` + OWASP/vibe-coding checks and receive a 3-tier (**Blocked / Needs Review / Info**) report with concrete patches.

### 3. CLI Scan & GitHub Action
```bash
munjigi-cli scan . --json
munjigi-cli scan https://github.com/owner/repo
```
```yaml
- uses: blueshadow62/munjigi@main
  with:
    target: "."
    fail-on-blocked: "true"
```

---

## Installation & Notes
- Download the installer for Windows (`Munjigi_*_x64-setup.exe`) or macOS (`.dmg`) from [GitHub Releases](../../../releases).
- RC builds are unsigned; verify integrity with the published `SHA256SUMS` file. On Windows 11 PCs with Smart App Control enabled, unsigned builds may be blocked (do not disable SAC).

## License
- **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
