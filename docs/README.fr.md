<p align="center">
  <a href="../README.md">한국어</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.es.md">Español</a> ·
  <strong>Français</strong> ·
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

> **Garde de sécurité léger Windows & macOS pour les skills IA, plugins et serveurs MCP (`.exe` / `.dmg`)**

**Munjigi** (coréen : 문지기, anglais : Latchward) protège votre ordinateur personnel contre les injections de prompts, le vol d'identifiants (`.env`, clés SSH, cookies), les scripts obfusqués et les mises à jour malveillantes (*rug pulls*) liés aux skills IA (`SKILL.md`), plugins et serveurs MCP — **sans dépendance Python, Node ou Docker**.

---

## Fonctionnalités clés (`v1.0.0-rc.1`)
1. **Analyse pré-installation sans exécution** : Inspecte les liens GitHub (dépôt ou sous-dossier), commandes `npx`/`uvx` et dossiers locaux avec protection SSRF, épinglage du SHA de commit, limites anti-bombe ZIP et alertes `export-ignore`/LFS.
2. **Moteur natif MIT ATR intégré** : 50 règles YAML essentielles (`skill-compromise` / `tool-poisoning`) compilées dans le binaire Rust, détection des caractères Unicode/Bidi invisibles (`[U+202E]`) et affichage strict en texte brut (`<SafeTextView>`).
3. **Hook de blocage pré-exécution (`munjigi-cli`, p95 ~49 ms)** : Activation/désactivation en un clic pour Claude Code, Codex et Cursor ; bloque la lecture de `.env`/SSH, `curl | bash`, `irm | iex` et PowerShell encodé avant exécution.
4. **Épinglage du hash de dossier complet** : Détecte toute modification de script annexe même si `SKILL.md` reste identique.
5. **Quarantaine sécurisée en 2 étapes, restauration et suppression définitive** : Mise en quarantaine réversible en un clic ou suppression définitive après double confirmation et vérification stricte des chemins.
6. **Audit et masquage sécurisé des clés API en clair + bilan sécurité OS** : Sauvegarde automatique puis masquage atomique des clés exposées, plus contrôle Windows/macOS sans droits administrateur.
7. **Analyse approfondie optionnelle via votre CLI IA local** : 100 % hors ligne par défaut ; n'invoque votre CLI Claude Code / Codex / Gemini en lecture seule qu'à la demande.
8. **8 langues à bascule instantanée** : coréen, anglais, japonais, chinois (simplifié et traditionnel), espagnol, français et allemand.

## Installation et licence
- Téléchargez l'installateur sur [GitHub Releases](../../../releases) et vérifiez `SHA256SUMS`.
- Licence : **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
