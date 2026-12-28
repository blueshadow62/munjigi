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
  <strong>Русский</strong> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Мунджиги (Munjigi / Latchward)

> **Лёгкий страж безопасности для Windows и macOS для ИИ-навыков, плагинов и MCP-серверов (`.exe` / `.dmg`)**

**Мунджиги** (кор.: 문지기, англ.: Latchward) защищает ваш ПК от промпт-инъекций, кражи секретов (`.env`, SSH-ключей, cookie), обфусцированных скриптов и вредоносных обновлений (*rug pull*) при работе с ИИ-навыками (`SKILL.md`), плагинами и MCP-серверами — **без зависимостей от Python, Node или Docker**.

## Основные возможности
1. **Проверка ссылок и команд до установки (без запуска)**: Статический анализ ссылок GitHub (репозиторий и подкаталог), команд `npx`/`uvx` и локальных папок с защитой от SSRF, фиксацией commit SHA, лимитами против ZIP-бомб и предупреждениями `export-ignore`/LFS.
2. **Встроенный движок правил MIT ATR**: 50 ключевых YAML-правил (`skill-compromise` / `tool-poisoning`) вшиты в Rust-бинарник, обнаружение скрытых символов Unicode/Bidi (`[U+202E]`) и безопасный вывод чистого текста (`<SafeTextView>`).
3. **Хук блокировки до выполнения (`munjigi-cli`, p95 ~49 мс)**: Подключение/отключение в один клик для Claude Code, Codex и Cursor; блокирует чтение `.env`/SSH, `curl | bash`, `irm | iex` и закодированный PowerShell до запуска.
4. **Фиксация хеша всей папки навыка**: Отслеживает изменения любых вложенных скриптов, даже если `SKILL.md` не менялся.
5. **Двухэтапный карантин, восстановление и удаление**: Мгновенная изоляция с восстановлением в один клик или окончательное удаление после подтверждения и проверки пути.
6. **Поиск и безопасное скрытие API-ключей + проверка защиты ОС**: Автоматическая резервная копия и атомарная маскировка + проверка Windows/macOS без прав администратора.
7. **Опциональный глубокий анализ через локальный ИИ-CLI**: По умолчанию 100% офлайн; запускает Claude Code / Codex / Antigravity CLI (agy) в режиме только чтения только по кнопке.
8. **Мгновенное переключение между 15 языками**.

## Установка и лицензия
- Скачайте установщик в [GitHub Releases](../../../releases) и проверьте `SHA256SUMS`.
- Лицензия: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
