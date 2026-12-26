# Munjigi (문지기 / Latchward) Design System

- **Selected Profile**: **Profile B — SaaS Product & Data Dashboard (IBM Carbon + Ant Design)**
- **Single Source of Truth**: `app/src/tokens.css` (imported by `app/src/styles.css`)
- **Brand Identity**: Korean heritage palette mapped cleanly onto semantic tokens:
  - Deep Ink Navy (`#17324D`) — sidebar, primary actions, headings
  - Munjigi Teal (`#2A9D8F` / deep `#17695F`) — protected status, focus rings
  - Warm Hanji Cream (`#FFF4DC`) & Paper (`#FFFCF5`) — active navigation, calm canvas
  - Amber (`#F4A72C` / deep `#825000`) — needs-review warnings
  - Blocked Red (`#D93A3A` / deep `#B32626`) — blocked/destructive states

## Hard Constraints
1. **Zero arbitrary pixel literals** in CSS: use `var(--space-*)`, `var(--radius-*)`, `var(--font-size-*)`, `var(--control-height-*)`, `var(--color-*)`, `var(--shadow-*)` exclusively.
2. **Profile B Preset**:
   - `--radius-card: var(--radius-md)` (`8px`)
   - `--radius-control: var(--radius-sm)` (`4px`)
   - `--section-gap: var(--space-300)` (`24px`)
   - `--card-padding: var(--space-200)` (`16px`)
   - `--control-height-default: var(--control-height-sm)` (`32px` desktop compact; `44px` on `< 600px` mobile)
3. **Typography Hierarchy**: `Display (32px) > H1 (24px) > H2 (20px) > H3 (16px) >= Body (14px) >= Body-sm (13px) >= Caption (12px)`.
4. **Data Tables & KPIs**: Right-align numeric values with `tabular-nums` (`.ds-tabular`), wrap wide tables in `.ds-table-scroll`.
5. **Security UI Non-Negotiable**: Untrusted excerpts render strictly as plain text via `<SafeTextView>` with visible `[U+202E]` / `[U+200B]` badges; zero `dangerouslySetInnerHTML`.
