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
  <a href="README.pl.md">Polski</a> ·
  <strong>Türkçe</strong>
</p>

# Munjigi (문지기 / Latchward)

> **Yapay zeka becerileri, eklentiler ve MCP sunucuları için hafif Windows & macOS güvenlik koruyucusu (`.exe` / `.dmg`)**

**Munjigi** (Korece: 문지기, İngilizce: Latchward), yapay zeka becerileri (`SKILL.md`), eklentiler ve MCP sunucularını kullanırken bilgisayarınızı istem enjeksiyonu, kimlik bilgisi hırsızlığı (`.env`, SSH anahtarları, çerezler), gizlenmiş betikler ve kötü niyetli güncellemelere (*rug pull*) karşı **Python, Node veya Docker gerektirmeden** korur.

## Temel Özellikler
1. **Çalıştırmadan Kurulum Öncesi Tarama**: GitHub bağlantıları (depo ve alt klasör), `npx`/`uvx` komutları ve yerel klasörleri SSRF koruması, commit SHA sabitleme, ZIP bombası sınırları ve `export-ignore`/LFS uyarılarıyla statik olarak inceler.
2. **Yerleşik MIT ATR Kural Motoru**: Rust ikilisine gömülü 50 temel YAML kuralı (`skill-compromise` / `tool-poisoning`), gizli Unicode/Bidi karakter tespiti (`[U+202E]`) ve güvenli düz metin görünümü (`<SafeTextView>`).
3. **Çalıştırma Öncesi Engelleme Kancası (`munjigi-cli`, p95 ~49 ms)**: Claude Code, Codex ve Cursor için tek tıkla bağlan/ayır; `.env`/SSH okumalarını, `curl | bash`, `irm | iex` ve kodlanmış PowerShell komutlarını çalışmadan engeller.
4. **Tüm Klasör Hash Sabitleme**: `SKILL.md` değişmese bile yan betiklerdeki değişiklikleri yakalar.
5. **2 Aşamalı Güvenli Karantina, Geri Yükleme ve Kalıcı Silme**: Tek tıkla karantina/geri yükleme veya çift onay + sıkı yol doğrulamasıyla kalıcı silme.
6. **Düz Metin API Anahtarı Denetimi ve Güvenli Maskeleme + İşletim Sistemi Durumu**: Otomatik yedekleme sonrası atomik maskeleme ve yönetici yetkisi gerektirmeyen Windows/macOS güvenlik kontrolü.
7. **İsteğe Bağlı Yerel AI CLI Derin Analizi**: Varsayılan olarak %100 çevrimdışıdır; yalnızca düğmeye bastığınızda yerel Claude Code / Codex / Antigravity CLI (agy)'yi salt okunur modda çağırır.
8. **15 Dilde Anında Geçiş**.

## Kurulum ve Lisans
- Kurulum dosyasını [GitHub Releases](../../../releases) üzerinden indirin ve `SHA256SUMS` ile doğrulayın.
- Lisans: **Apache-2.0** ([LICENSE](../LICENSE) · [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md))
