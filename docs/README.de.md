<p align="center">
  <a href="../README.md">한국어 (문지기)</a> ·
  <a href="README.en.md">English (Latchward)</a> ·
  <a href="README.ja.md">日本語 (ムンジギ)</a> ·
  <a href="README.zh-CN.md">简体中文 (门吉奇)</a> ·
  <a href="README.zh-TW.md">繁體中文 (門吉奇)</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <strong>Deutsch</strong>
</p>

# Munjigi (문지기 / Latchward)

> **Leichtgewichtiger Windows- & macOS-Sicherheitswächter für KI-Skills, Plugins und MCP-Server (`.exe` / `.dmg`)**

**Munjigi** (Koreanisch: 문지기, Englisch: Latchward) schützt deinen PC vor Prompt-Injection, Diebstahl von Zugangsdaten (`.env`, SSH-Schlüssel, Cookies), verschleierten Skripten und manipulierten Updates (*Rug Pulls*) bei der Nutzung von KI-Skills (`SKILL.md`), Plugins und MCP-Servern — **ganz ohne Python-, Node- oder Docker-Abhängigkeiten**.

---

## Hauptfunktionen (`v1.0.0-rc.1`)
1. **Vorab-Prüfung ohne Ausführung**: Prüft GitHub-URLs (Repository & Unterordner), `npx`/`uvx`-Befehle und lokale Ordner statisch mit SSRF-Schutz, Commit-SHA-Pinning, ZIP-Bomb-Grenzen sowie `export-ignore`/LFS-Warnungen.
2. **Integrierte MIT-ATR-Regel-Engine**: 50 zentrale YAML-Regeln (`skill-compromise` / `tool-poisoning`) direkt im Rust-Binary, Erkennung unsichtbarer Unicode-/Bidi-Zeichen (`[U+202E]`) und sichere Klartext-Anzeige (`<SafeTextView>`).
3. **Pre-Execution-Hook (`munjigi-cli`, p95 ~49 ms)**: Ein-Klick-Verbindung/Trennung für Claude Code, Codex und Cursor; blockiert `.env`/SSH-Zugriffe, `curl | bash`, `irm | iex` und kodiertes PowerShell vor der Ausführung.
4. **Hash-Pinning des gesamten Skill-Ordners**: Erkennt Änderungen an mitgelieferten Skripten, selbst wenn `SKILL.md` unverändert bleibt.
5. **Zweistufige Quarantäne, Wiederherstellung & endgültiges Löschen**: Sicheres Isolieren mit Ein-Klick-Wiederherstellung oder endgültiges Löschen nach Zweitbestätigung und strikter Pfadprüfung.
6. **Klartext-API-Key-Prüfung & sichere Schwärzung + OS-Sicherheitsstatus**: Automatisches Backup vor atomarer Schwärzung sowie Windows-/macOS-Statusprüfung ohne Admin-Rechte.
7. **Optionale Tiefenanalyse per lokalem KI-CLI**: Standardmäßig 100 % offline; ruft dein abonniertes Claude Code / Codex / Gemini CLI nur auf Knopfdruck im Schreibschutzmodus auf.
8. **8 Sprachen mit Sofortwechsel**: Koreanisch, Englisch, Japanisch, Chinesisch (Vereinfacht & Traditionell), Spanisch, Französisch und Deutsch.

## Installation & Lizenz
- Lade den Installer unter [GitHub Releases](../../../releases) herunter und prüfe die `SHA256SUMS`.
- Lizenz: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
