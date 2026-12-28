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
  <a href="README.it.md">Italiano</a> ·
  <strong>Polski</strong> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Munjigi (문지기 / Latchward)

> **Lekki strażnik bezpieczeństwa dla Windows i macOS dla skilli AI, wtyczek i serwerów MCP (`.exe` / `.dmg`)**

**Munjigi** (koreański: 문지기, angielski: Latchward) chroni Twój komputer przed atakami prompt injection, kradzieżą poświadczeń (`.env`, klucze SSH, ciasteczka), zaciemnionymi skryptami i złośliwymi aktualizacjami (*rug pull*) podczas korzystania ze skilli AI (`SKILL.md`), wtyczek i serwerów MCP — **bez wymagań Python, Node ani Docker**.

## Główne funkcje
1. **Skaner przed instalacją bez uruchamiania kodu**: Analizuje statycznie linki GitHub (repozytorium i podkatalog), polecenia `npx`/`uvx` oraz lokalne foldery z ochroną SSRF, przypinaniem commit SHA, limitami anty-ZIP-bomb i ostrzeżeniami `export-ignore`/LFS.
2. **Wbudowany silnik reguł MIT ATR**: 50 kluczowych reguł YAML (`skill-compromise` / `tool-poisoning`) wkompilowanych w plik binarny Rust, wykrywanie ukrytych znaków Unicode/Bidi (`[U+202E]`) oraz bezpieczny widok czystego tekstu (`<SafeTextView>`).
3. **Hook blokujący przed uruchomieniem (`munjigi-cli`, p95 ~49 ms)**: Podłączanie/odłączanie jednym kliknięciem dla Claude Code, Codex i Cursor; blokuje odczyt `.env`/SSH, `curl | bash`, `irm | iex` i zakodowany PowerShell przed wykonaniem.
4. **Przypinanie hasha całego folderu**: Wykrywa zmiany w dołączonych skryptach nawet gdy `SKILL.md` pozostaje bez zmian.
5. **Dwuetapowa kwarantanna, przywracanie i trwałe usuwanie**: Izolacja i przywracanie jednym kliknięciem lub trwałe usunięcie po podwójnym potwierdzeniu i walidacji ścieżki.
6. **Audyt i bezpieczne maskowanie kluczy API + stan bezpieczeństwa systemu**: Automatyczna kopia zapasowa przed atomowym maskowaniem oraz sprawdzenie Windows/macOS bez praw administratora.
7. **Opcjonalna dogłębna analiza przez lokalne CLI AI**: Domyślnie 100% offline; wywołuje Twoje lokalne Claude Code / Codex / Antigravity CLI (agy) w trybie tylko do odczytu wyłącznie po kliknięciu przycisku.
8. **Natychmiastowe przełączanie między 15 językami**.

## Instalacja i licencja
- Pobierz instalator z [GitHub Releases](../../../releases) i sprawdź `SHA256SUMS`.
- Licencja: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
