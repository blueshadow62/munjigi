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
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <strong>Italiano</strong> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Munjigi (문지기 / Latchward)

> **Guardiano di sicurezza leggero per Windows e macOS per skill IA, plugin e server MCP (`.exe` / `.dmg`)**

**Munjigi** (coreano: 문지기, inglese: Latchward) protegge il tuo PC da prompt injection, furto di credenziali (`.env`, chiavi SSH, cookie), script offuscati e aggiornamenti malevoli (*rug pull*) quando usi skill IA (`SKILL.md`), plugin e server MCP — **senza dipendenze da Python, Node o Docker**.

## Funzionalità principali
1. **Scansione pre-installazione senza esecuzione**: Analizza link GitHub (repo o sottocartella), comandi `npx`/`uvx` e cartelle locali con protezione SSRF, blocco commit SHA, limiti anti-ZIP-bomb e avvisi `export-ignore`/LFS.
2. **Motore MIT ATR integrato**: 50 regole YAML principali (`skill-compromise` / `tool-poisoning`) compilate nel binario Rust, rilevamento caratteri Unicode/Bidi invisibili (`[U+202E]`) e vista testo puro sicura (`<SafeTextView>`).
3. **Hook di blocco pre-esecuzione (`munjigi-cli`, p95 ~49 ms)**: Connessione/disconnessione in un clic per Claude Code, Codex e Cursor; blocca letture `.env`/SSH, `curl | bash`, `irm | iex` e PowerShell codificato prima dell'esecuzione.
4. **Blocco hash dell'intera cartella**: Rileva modifiche agli script allegati anche se `SKILL.md` non cambia.
5. **Quarantena sicura in 2 passaggi, ripristino ed eliminazione definitiva**: Isola e ripristina in un clic, oppure elimina definitivamente dopo doppia conferma e verifica rigorosa dei percorsi.
6. **Audit e oscuramento sicuro delle chiavi API + controllo sicurezza OS**: Backup automatico prima dell'oscuramento atomico e controllo Windows/macOS senza privilegi di amministratore.
7. **Analisi approfondita opzionale con la tua CLI IA locale**: 100% offline per impostazione predefinita; invoca Claude Code / Codex / Antigravity CLI (agy) in sola lettura solo quando clicchi il pulsante.
8. **15 lingue con cambio istantaneo**.

## Installazione e licenza
- Scarica l'installer da [GitHub Releases](../../../releases) e verifica `SHA256SUMS`.
- Licenza: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
