import type { Tone } from "../lib/status";

const FACE: Record<Tone, string> = {
  ok: "var(--color-tone-ok-border)",
  review: "var(--color-tone-review-border)",
  blocked: "var(--color-tone-blocked-border)",
  off: "var(--color-bg-surface)",
};

/** A안 '갓을 쓴 문'. 뜻은 곁의 글자가 전하므로 그림은 보조 기술에서 숨긴다. */
export function GatGate({ tone, className }: { tone: Tone; className?: string }) {
  const frame = tone === "off" ? "var(--color-tone-off-border)" : "var(--color-brand-primary)";
  return (
    <svg viewBox="165 92 694 840" className={className} aria-hidden="true" focusable="false">
      <path d="M410 115q2-13 15-13h174q13 0 15 13l25 210H385z" fill={frame} />
      <rect x="175" y="311" width="674" height="48" rx="12" fill={frame} />
      <path d="M264 880V553a248 248 0 0 1 496 0v327z" fill={frame} />
      <path d="M314 875V556a198 198 0 0 1 396 0v319z" fill={FACE[tone]} />
      <rect x="237" y="874" width="550" height="48" fill={frame} />
      {tone === "ok" && (
        <>
          <circle cx="420" cy="557" r="58" fill="var(--color-brand-hanji)" />
          <circle cx="604" cy="557" r="58" fill="var(--color-brand-hanji)" />
          <circle cx="423" cy="557" r="25" fill="var(--color-brand-primary)" />
          <circle cx="601" cy="557" r="25" fill="var(--color-brand-primary)" />
        </>
      )}
      {tone === "review" && (
        <>
          <rect x="478" y="450" width="68" height="230" rx="14" fill="var(--color-brand-primary)" />
          <rect x="478" y="722" width="68" height="68" rx="14" fill="var(--color-brand-primary)" />
        </>
      )}
      {tone === "blocked" && (
        <rect
          x="215"
          y="570"
          width="594"
          height="122"
          rx="16"
          fill="var(--color-brand-hanji)"
          stroke="var(--color-brand-primary)"
          strokeWidth="24"
        />
      )}
      {tone === "off" && (
        <>
          <rect x="362" y="548" width="116" height="26" rx="13" fill="var(--color-tone-off-border)" />
          <rect x="546" y="548" width="116" height="26" rx="13" fill="var(--color-tone-off-border)" />
        </>
      )}
    </svg>
  );
}
