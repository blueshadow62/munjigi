---
name: munjigi-security-audit
description: >-
  Embed the Munjigi Security Protocol (Zero-Trust UI, Fail-Safe, Secret Isolation,
  Two-Step Destructive Guards, Pre-Release Gate) into vibe coding, and run
  comprehensive security audits on local apps, web apps, skills, or GitHub URLs
  using munjigi-cli + OWASP/vibe-coding checklists. Use whenever building or
  reviewing a program, web app, mobile app, AI skill, or MCP server for security.
---

# Munjigi Security Protocol & Vibe-Coding Audit Skill

This skill provides **two modes** for safe vibe coding of programs, web apps, mobile apps, AI skills, and MCP servers:

1. **Protocol Mode (Build Secure-by-Design)** — Apply Munjigi's 5 core security principles *while* designing and writing code.
2. **Audit Mode (Security Inspection & Remediation)** — Inspect an existing workspace, GitHub URL, or install command (`npx`/`uvx`) and produce an actionable 3-tier report (**Blocked / Needs Review / Info**) with concrete patches.

---

## Mode A — Protocol Mode (When Building Apps / Web Apps / Programs)

Read [references/protocol.md](./references/protocol.md) before writing code and enforce all 5 principles automatically:

1. **Zero-Trust UI & Input Boundary**:
   - Never render untrusted text, user input, file excerpts, or LLM outputs as raw HTML/Markdown (`dangerouslySetInnerHTML`, `innerHTML`, `v-html` forbidden).
   - Set a strict Content Security Policy (`default-src 'self'`).
   - Visualize hidden Unicode / Bidi override characters (`U+202E`, `U+200B`) when displaying untrusted strings.
2. **Fail-Safe ("Never Show Failure as Green")**:
   - Parse failures, missing credentials, timeouts, and permission check errors must NEVER default to `allow` / `safe` / green. Surface explicit `needs_review` or `blocked` states.
3. **Secret Isolation & Atomic Config Writes**:
   - Never expose secrets in client bundles (`VITE_*`, `NEXT_PUBLIC_*`, `REACT_APP_*`) or commit `.env` files.
   - Redact API keys/tokens on the backend before logging or sending excerpts to the UI.
   - Mutate critical config files atomically (`backup -> write .tmp -> rename`).
4. **Two-Step Destructive, Path & SSRF Guards**:
   - Validate file paths with canonicalization + allowed-root prefix check (block `..` traversal and symlink escapes).
   - Enforce host allowlists on server-side fetches (block private IPs / `127.0.0.1` / `169.254.169.254` SSRF).
   - Protect permanent deletion with quarantine/backup + secondary confirmation (default focus on Cancel).
5. **Pre-Release Security Gate**:
   - Before declaring a build or deployment ready, run **Mode B (Audit Mode)** and resolve every `Blocked` finding.

---

## Mode B — Audit Mode (When Reviewing a Project or GitHub Link)

### Step 1: Run `munjigi-cli scan` (If Installed)
Check whether `munjigi-cli` is available on PATH (or in the Munjigi install directory):

```bash
munjigi-cli scan <target-folder-or-github-url> --json
```

- Exit code `2` indicates at least one `Blocked` finding; exit code `0` indicates no `Blocked` findings (still inspect `NeedsReview` findings and `parseWarnings`).
- If `munjigi-cli` is not installed on the machine, proceed directly to Step 2 without failing.

### Step 2: Run the Vibe-Coding & OWASP Checklist
Read [references/vibe-audit-checklist.md](./references/vibe-audit-checklist.md) and inspect the codebase across all 5 domains:
1. Secrets, `.env`, and Frontend Bundle Leaks
2. Injection & XSS (SQL/NoSQL, Shell/Command, Path Traversal, SSRF, Unsafe HTML)
3. Auth, Authorization, CORS, and Session Safety
4. Supply Chain & Hidden Payload Checks (`package.json` `postinstall`, obfuscated scripts, hidden Unicode/Bidi)
5. AI-Specific Threats (Prompt Injection, Over-privileged Tools, Unvalidated Model Outputs)

### Step 3: Present an Actionable 3-Tier Report (No Opaque 0–100 Scores)
Group all findings using Munjigi's 3 action tiers:
- **Blocked (차단함 — Must fix before running/deploying)**: Critical secrets, RCE/command injection, XSS, SQLi, SSRF, active malicious payloads.
- **Needs Review (확인 필요 — Verify intent & harden)**: Permissive CORS, missing rate limits, `postinstall` hooks, parse failures, unpinned hashes.
- **Info (참고 — Hardening suggestions)**: CSP tightening, security headers, dependency hygiene.

For every `Blocked` and `Needs Review` item, provide:
1. **What** (`file:line` + redacted excerpt — never print raw secrets)
2. **Why it is risky** (1 concise sentence)
3. **Recommended fix** (exact patch or code snippet)

Never claim "100% safe" — state **"No known issues found within inspected scope"** and list what was not inspected (e.g., runtime penetration testing or third-party transitive dependencies).
