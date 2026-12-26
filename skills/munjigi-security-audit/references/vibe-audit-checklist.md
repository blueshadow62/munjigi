# Vibe-Coding Security Audit Checklist

Inspect every applicable category and report findings in Munjigi's 3-tier format (`Blocked` / `Needs Review` / `Info`).

## 1. Secrets & Configuration
- [ ] Hardcoded API keys (`sk-`, `ghp_`, `github_pat_`, `AKIA`, `AIza`, `xoxb-`, private keys, DB passwords) in source or git history.
- [ ] `.env` files tracked in git or missing from `.gitignore`.
- [ ] Secrets leaked via client-exposed env prefixes (`VITE_*`, `NEXT_PUBLIC_*`, `REACT_APP_*`).

## 2. Injection & Untrusted Rendering
- [ ] **XSS**: `dangerouslySetInnerHTML`, `innerHTML`, `outerHTML`, `v-html`, `eval()`, `new Function()`, unescaped SVG/HTML rendering.
- [ ] **SQL / NoSQL Injection**: string concatenation or template literals in queries instead of parameterized queries.
- [ ] **Command Injection**: `child_process.exec`, `subprocess(..., shell=True)`, `os.system`, `Invoke-Expression`, piped remote scripts (`curl | sh`, `irm | iex`).
- [ ] **Path Traversal**: user-controlled paths joined without canonicalization & root boundary check.
- [ ] **SSRF**: server-side `fetch`/`axios`/`requests`/`ureq` to user-supplied URLs without host/IP validation.

## 3. Authentication, Authorization & Web Security
- [ ] Missing auth or ownership checks (IDOR) on API routes / server actions / IPC commands.
- [ ] Overly permissive CORS (`Access-Control-Allow-Origin: *` combined with credentials, or wildcard on sensitive local daemons).
- [ ] Weak JWT handling (missing signature verification, `alg: none`, hardcoded weak secret) or missing cookie flags (`HttpOnly`, `Secure`, `SameSite`).
- [ ] Missing rate limiting or request body size limits on public endpoints.

## 4. Supply Chain & Hidden Threats
- [ ] Suspicious `preinstall` / `install` / `postinstall` scripts in `package.json`.
- [ ] Obfuscated payloads (`base64` decode + exec, `-EncodedCommand`, high-entropy blobs).
- [ ] Invisible Unicode / Bidi override characters (`U+200B`, `U+202E`, etc.) in code, prompts, or `SKILL.md`.
- [ ] Unexpected outbound webhooks (Discord/Telegram webhooks, unknown raw IPs).

## 5. AI & Agent-Specific Risks (If Applicable)
- [ ] Prompt injection vectors where untrusted user/web content is concatenated directly into system instructions without delimiters or output validation.
- [ ] Over-privileged agent tools (unrestricted shell/filesystem write without user approval or sandbox).
- [ ] Unpinned external skills/MCP servers without integrity hash verification.
