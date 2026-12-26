# Munjigi Security Protocol (Secure-by-Design Reference)

Apply these 5 engineering rules whenever vibe-coding desktop apps, web apps, APIs, CLI tools, or AI agents.

## 1. Zero-Trust UI & Input Boundary
- Treat all user input, external API responses, file contents, and LLM outputs as untrusted data.
- Render untrusted text with framework text interpolation only; forbid `dangerouslySetInnerHTML`, `innerHTML`, `document.write`, `v-html`, and unescaped HTML template strings.
- Configure a restrictive CSP (`default-src 'self'; script-src 'self'; object-src 'none'`).
- In desktop/WebView apps (Tauri/Electron), never expose raw shell, filesystem, or unrestricted HTTP plugins to the renderer; pass opaque IDs and validate everything on the backend.

## 2. Fail-Safe State & Error Handling ("Never Green on Failure")
- If a parser, validator, auth check, or policy loader fails or times out, fail closed (or mark explicitly degraded/needs-review) — never silently return `true` / `ok` / green.
- Catch panics/unhandled rejections at security boundaries so crashes do not bypass checks.

## 3. Secret Isolation & Atomic Persistence
- Store API keys, DB credentials, and signing secrets only in server/backend environment variables or OS keychains.
- Never place secrets in `VITE_*`, `NEXT_PUBLIC_*`, `PUBLIC_*`, or client-bundled JSON files.
- Ensure `.env` and `.env.*` are in `.gitignore` before the first commit.
- Redact secret patterns (`sk-`, `ghp_`, `AKIA`, `AIza`, `xoxb-`, JWTs) before writing logs or returning error previews to the UI.
- Write critical config/policy files atomically (`backup original -> write .tmp -> rename`).

## 4. Two-Step Destructive, Path & Network Guards
- **Path Safety**: Canonicalize both the allowed root and target path; verify `target.starts_with(root)` and reject `..`, drive escapes, and untrusted symlinks.
- **SSRF Safety**: On backend URL fetchers, enforce `https://`, allowlist target hosts, reject private/loopback/link-local IP ranges, and bound download + decompressed sizes.
- **Command Safety**: Never interpolate untrusted strings into `sh -c`, `cmd /c`, or `powershell -Command`; pass explicit argument arrays (`spawn`/`Command::new`) only.
- **Destructive Actions**: Prefer reversible quarantine/soft-delete with backup; require explicit secondary confirmation (default focus on Cancel) for permanent deletion.

## 5. Pre-Release Security Gate
- Before publishing or deploying:
  1. Run `munjigi-cli scan . --json` (or manual static audit) with 0 `Blocked` findings.
  2. Verify no plaintext secrets exist in tracked files or git diff.
  3. Verify auth, authorization, and CORS restrictions on all state-changing endpoints.
