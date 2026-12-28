<p align="center">
  <strong>한국어</strong> ·
  <a href="docs/README.en.md">English</a> ·
  <a href="docs/README.ja.md">日本語</a> ·
  <a href="docs/README.zh-CN.md">简体中文</a> ·
  <a href="docs/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/README.es.md">Español</a> ·
  <a href="docs/README.fr.md">Français</a> ·
  <a href="docs/README.de.md">Deutsch</a> ·
  <a href="docs/README.pt-BR.md">Português (BR)</a> ·
  <a href="docs/README.ru.md">Русский</a> ·
  <a href="docs/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/README.id.md">Bahasa Indonesia</a> ·
  <a href="docs/README.it.md">Italiano</a> ·
  <a href="docs/README.pl.md">Polski</a> ·
  <a href="docs/README.tr.md">Türkçe</a>
</p>

# 문지기 · Latchward (Munjigi)

> **AI 스킬 · 플러그인 · MCP 서버를 위한 Windows / macOS 경량 보안 가드 (`.exe` / `.dmg`)**

**문지기**(영어명 **Latchward**, 기타 언어 **Munjigi**)는 개인 PC에서 GitHub AI 스킬(`SKILL.md`), 플러그인, MCP 서버, AI 코딩 에이전트(Claude Code, Codex, Cursor, Antigravity CLI (agy) 등)를 사용할 때 발생하는 보안 위협을 **Python/Node/Docker 의존성 없이 단일 데스크톱 앱**으로 방어합니다.

---

## 주요 기능 (`v1.0.0`)

1. **링크 · 설치 명령 사전 검사 (실행 없음)**
   - GitHub 저장소 URL, 특정 하위 폴더 URL(`.../tree/main/skills/...`), `npx`/`uvx` 설치 명령, 로컬 폴더를 실행하지 않고 정적 분석합니다.
   - SSRF·경로 탐색 차단, 커밋 SHA 고정, ZIP 폭탄 방지(압축 15MB / 해제 25MB / 500파일 상한), `.gitattributes` `export-ignore`/LFS 경고를 지원합니다.
2. **내장 MIT ATR 룰 엔진 + 오프라인 정적 스캐너**
   - `Agent-Threat-Rule/agent-threat-rules`(MIT) 50개 핵심 `skill-compromise` / `tool-poisoning` YAML 규칙을 Rust 바이너리에 컴파일 타임 내장했습니다.
   - 숨은 유니코드/Bidi 제어 문자(`[U+202E]`, `[U+200B]`)를 탐지하고, 검사 대상은 절대 HTML로 렌더링하지 않는 순수 텍스트 뷰어(`<SafeTextView>`)로 표시합니다.
3. **실행 전 차단 훅 (`munjigi-cli`, Windows Defender 활성 실측 p95 ~49ms)**
   - Claude Code · Codex · Cursor · Antigravity CLI 훅을 연결하거나 해제합니다. Antigravity는 `~/.gemini/config/hooks.json` 원본을 백업하고 `munjigi-guard` 항목만 변경합니다.
   - `.env`·SSH 키·자격증명 읽기, `curl | bash`, `irm | iex`, 인코딩된 PowerShell 명령을 실행 직전에 차단합니다.
4. **스킬 폴더 전체 해시 승인 고정 (Rug Pull 방어)**
   - `SKILL.md`뿐 아니라 동봉 스크립트 전체의 SHA-256 트리 해시를 고정하고 업데이트 시 변경을 감지합니다.
5. **2단계 안전 격리 · 복원 · 영구 삭제**
   - 의심 스킬/MCP를 격리함으로 옮겨 즉시 비활성화(원클릭 복원 가능)하거나, 2차 확인 및 안전 경로 검증 후 영구 삭제합니다.
6. **평문 비밀키 노출 점검 & 안전 가림 + OS 보안 태세 점검**
   - AI 설정 파일의 평문 API 키를 탐지해 원본 자동 백업 후 원자적으로 `[REDACTED_BY_MUNJIGI]`로 가립니다.
   - Windows(Defender·방화벽·UAC·시작프로그램) / macOS(Gatekeeper·FileVault) 비관리자 점검을 제공합니다.
7. **구독 중인 AI CLI 심층 분석 (선택 기능)**
   - 기본 검사는 100% 오프라인이며, 사용자가 버튼을 누를 때만 PC에 로그인된 Claude Code / Codex / Antigravity CLI (agy)를 읽기 전용으로 호출합니다.
   - **AI 채팅**에서 질문을 보내면 선택한 AI에 질문, 화면 보안 요약, 최근 메시지 최대 6개를 합쳐 4,000자까지 전달합니다. 알려진 키 형식은 가리지만 비밀 정보는 입력하지 마세요. 기록 · 설정에서 CLI 설치 안내와 로그인 링크를 찾을 수 있습니다.
8. **15개 언어 즉시 전환**
   - 한국어(`문지기`), 영어(`Latchward`), 일본어(`ムンジギ`), 중국어 간체(`门吉奇`), 중국어 번체(`門吉奇`), 스페인어, 프랑스어, 독일어, 브라질 포르투갈어, 러시아어, 베트남어, 인도네시아어, 이탈리아어, 폴란드어, 튀르키예어.

---

## 바이브코딩 보안 스킬 & 문지기 보안 프로토콜로 쓰기

데스크톱 앱(`.exe`/`.dmg`) 설치 없이도, 이 GitHub 링크만으로 **웹앱 · 모바일 앱 · 프로그램을 바이브코딩할 때 문지기 보안 프로토콜과 보안 검사를 바로 적용**할 수 있습니다.

### 1. AI 코딩 에이전트에 스킬 설치 (`skills/munjigi-security-audit`)
- **CLI로 설치**:
  ```bash
  npx skills add blueshadow62/munjigi
  ```
- **직접 연결**: Claude Code · Codex · Cursor · Antigravity CLI (agy)에서 `skills/munjigi-security-audit/SKILL.md`를 스킬로 추가하거나 이 저장소 링크(`https://github.com/blueshadow62/munjigi`)를 전달하세요.

### 2. 두 가지 활용 모드
- **프로토콜 모드 (개발 시작 시 보안 내장)**:  
  > *"문지기 보안 프로토콜 적용해서 이 웹앱 만들어줘"*  
  → 무신뢰 UI/입력 경계(XSS·CSP), 실패 안전("실패를 초록색으로 표시 금지"), 비밀키 격리·원자적 저장, 경로/SSRF/2단계 삭제 가드, 배포 전 게이트 5대 원칙을 코드 작성 규칙으로 자동 강제합니다.
- **감사 모드 (개발 중·완료 후 전수 검사)**:  
  > *"문지기로 현재 프로젝트(또는 이 GitHub 링크) 보안 검사해줘"*  
  → `munjigi-cli scan` + OWASP·바이브코딩 체크리스트(비밀키 노출, `VITE_*`/`NEXT_PUBLIC_*` 유출, XSS·인젝션·SSRF, CORS·인증, 숨은 유니코드·`postinstall`, 프롬프트 인젝션)를 점검하고 **차단함 / 확인 필요 / 참고** 3단계 리포트와 수정 패치를 제시합니다.

### 3. 터미널 스캔 & GitHub Actions 자동 검사
```bash
# 로컬 폴더 또는 GitHub URL 즉시 검사 (Blocked 발견 시 종료 코드 2)
munjigi-cli scan . --json
munjigi-cli scan https://github.com/owner/repo
```
```yaml
# 내 GitHub 저장소의 PR마다 자동 보안 검사 (GitHub Actions)
- uses: blueshadow62/munjigi@main
  with:
    target: "."
    fail-on-blocked: "true"
```

---

## 설치 및 주의사항
- [GitHub Releases](../../releases)에서 Windows(`Munjigi_*_x64-setup.exe`) 또는 macOS(`.dmg`) 설치 파일을 내려받으세요.
- 베타/RC 버전은 코드 서명이 없어 Windows SmartScreen 또는 macOS Gatekeeper 경고가 표시될 수 있습니다. 릴리스에 함께 제공되는 `SHA256SUMS`로 파일 무결성을 확인하세요.
- Windows 11에서 Smart App Control(SAC)이 켜져 있는 PC에서는 미서명 RC 버전이 차단될 수 있습니다(보안상 SAC 해제를 권장하지 않습니다).

## 빌드 방법
```bash
cargo test --workspace
cargo build --release -p munjigi-cli
cd app && pnpm install && pnpm typecheck && pnpm dlx @tauri-apps/cli build
```

## 개인정보처리방침
- [PRIVACY.md](PRIVACY.md)

## 라이선스
- **Apache-2.0** ([LICENSE](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md))
