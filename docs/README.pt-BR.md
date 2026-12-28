<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <strong>Português (BR)</strong> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# Munjigi (문지기 / Latchward)

> **Guardião de segurança leve para Windows e macOS para skills de IA, plugins e servidores MCP (`.exe` / `.dmg`)**

**Munjigi** (coreano: 문지기, inglês: Latchward) protege seu PC contra injeção de prompts, roubo de credenciais (`.env`, chaves SSH, cookies), scripts ofuscados e atualizações maliciosas (*rug pulls*) ao usar skills de IA (`SKILL.md`), plugins e servidores MCP — **sem precisar de Python, Node ou Docker**.

## Recursos principais
1. **Verificação pré-instalação sem execução**: Analisa links do GitHub (repositório ou subpasta), comandos `npx`/`uvx` e pastas locais com proteção SSRF, fixação de commit SHA, limites anti-ZIP-bomb e alertas de `export-ignore`/LFS.
2. **Motor MIT ATR integrado**: 50 regras YAML essenciais (`skill-compromise` / `tool-poisoning`) compiladas no binário Rust, detecção de caracteres Unicode/Bidi invisíveis (`[U+202E]`) e visualização segura em texto puro (`<SafeTextView>`).
3. **Hook de bloqueio pré-execução (`munjigi-cli`, p95 ~49 ms)**: Conexão/desconexão em um clique para Claude Code, Codex e Cursor; bloqueia leitura de `.env`/SSH, `curl | bash`, `irm | iex` e PowerShell codificado antes da execução.
4. **Fixação de hash da pasta inteira**: Detecta alterações em scripts anexos mesmo se `SKILL.md` não mudar.
5. **Quarentena segura em 2 etapas, restauração e exclusão permanente**: Isola e restaura em um clique ou exclui definitivamente após confirmação dupla e validação de caminho.
6. **Auditoria e ocultação segura de chaves API + postura de segurança do SO**: Backup automático antes da redação atômica + checagem Windows/macOS sem privilégios de administrador.
7. **Análise profunda opcional com sua CLI de IA local**: 100% offline por padrão; chama seu Claude Code / Codex / Antigravity CLI (agy) local em modo somente leitura apenas quando você clicar.
8. **15 idiomas com troca instantânea**.

## Instalação e licença
- Baixe o instalador em [GitHub Releases](../../../releases) e valide o `SHA256SUMS`.
- Licença: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
