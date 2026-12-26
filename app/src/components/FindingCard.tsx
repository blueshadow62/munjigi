import type { Finding } from "../bindings";
import { useI18n } from "../lib/i18n";
import { RuleText } from "./Message";
import { SafeTextView } from "./SafeTextView";
import { LevelBadge } from "./ui";

export function FindingLocation({ finding }: { finding: Finding }) {
  const { t, formatNumber } = useI18n();
  if (!finding.relativePath) return t("incident.no_path");
  return (
    <>
      <SafeTextView text={finding.relativePath} className="font-mono text-(length:--font-size-body-sm)" />
      {finding.line !== null && (
        <> · {t("incident.where_line", { line: formatNumber(finding.line) })}</>
      )}
    </>
  );
}

export function FindingCard({ finding }: { finding: Finding }) {
  const { t } = useI18n();
  return (
    <article className="rounded-(--radius-card) border border-line bg-(--color-bg-surface) p-4">
      <div className="flex items-start justify-between gap-3">
        <h4 className="font-semibold">
          <RuleText ruleId={finding.ruleId} part="title" params={finding.params} />
        </h4>
        <LevelBadge level={finding.actionLevel} />
      </div>
      <p className="mt-1">
        <RuleText ruleId={finding.ruleId} part="body" params={finding.params} />
      </p>
      <SafeTextView
        text={finding.excerpt}
        variant="block"
        truncated={finding.excerptTruncated}
        className="mt-3"
      />
      <p className="mt-2 text-(length:--font-size-body-sm) text-ink-soft">
        <FindingLocation finding={finding} />
        <br />
        <SafeTextView text={finding.ruleId} className="font-mono" /> ·{" "}
        {t(`severity.${finding.severity}`)} · {t(`confidence.${finding.confidence}`)} ·{" "}
        {t(`lane.${finding.lane}`)}
      </p>
    </article>
  );
}
