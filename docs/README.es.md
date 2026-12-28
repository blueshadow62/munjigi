<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <strong>Español</strong> ·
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

# Munjigi (문지기 / Latchward)

> **Guardián de seguridad ligero para Windows y macOS para habilidades de IA, plugins y servidores MCP (`.exe` / `.dmg`)**

**Munjigi** (en coreano: 문지기, en inglés: Latchward) protege tu equipo personal frente a inyecciones de prompts, robo de credenciales (`.env`, claves SSH, cookies), scripts ofuscados y actualizaciones maliciosas (*rug pulls*) al usar habilidades de IA (`SKILL.md`), plugins y servidores MCP, **sin requerir Python, Node ni Docker**.

---

## Características principales (`v1.0.0-rc.1`)
1. **Escáner previo a la instalación (sin ejecución)**: Analiza enlaces de GitHub (repositorio o subcarpeta), comandos `npx`/`uvx` y carpetas locales con protección SSRF, fijado de commit SHA, límites anti-ZIP-bomb y alertas de `export-ignore`/LFS.
2. **Motor nativo MIT ATR integrado**: 50 reglas YAML clave (`skill-compromise` / `tool-poisoning`) compiladas en Rust, detección de caracteres Unicode/Bidi ocultos (`[U+202E]`) y visualización estricta en texto plano (`<SafeTextView>`).
3. **Hook de bloqueo previo a la ejecución (`munjigi-cli`, p95 ~49 ms)**: Conexión/desconexión en un clic para Claude Code, Codex y Cursor; bloquea lecturas de `.env`/SSH, `curl | bash`, `irm | iex` y PowerShell codificado antes de ejecutarse.
4. **Fijado de hash de carpeta completa**: Detecta cambios en scripts adjuntos incluso si `SKILL.md` no cambia.
5. **Cuarentena segura en 2 pasos, restauración y eliminación permanente**: Aísla y restaura en un clic, o elimina definitivamente tras confirmación secundaria y validación estricta de rutas.
6. **Auditoría y ocultación segura de claves API + estado de seguridad del SO**: Detecta claves en texto plano, crea respaldo automático y aplica redacción atómica.
7. **Análisis profundo opcional con tu CLI de IA**: 100% sin conexión por defecto; solo llama en modo solo lectura a tu Claude Code / Codex / Antigravity CLI (agy) local si haces clic en el botón.
8. **8 idiomas con cambio instantáneo**: coreano, inglés, japonés, chino (simplificado y tradicional), español, francés y alemán.

## Instalación y licencia
- Descarga el instalador desde [GitHub Releases](../../../releases) y verifica el archivo `SHA256SUMS`.
- Licencia: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
