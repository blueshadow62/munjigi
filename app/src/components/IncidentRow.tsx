import type { IncidentSummary } from "../bindings";
import { useI18n } from "../lib/i18n";
import { RuleText } from "./Message";
import { LevelBadge } from "./ui";

export function IncidentRow({
  incident,
  selected = false,
  onSelect,
}: {
  incident: IncidentSummary;
  selected?: boolean;
  onSelect: () => void;
}) {
  const { t, formatRelative } = useI18n();
  return (
    <button
      type="button"
      onClick={onSelect}
      aria-current={selected || undefined}
      className="flex w-full items-start justify-between gap-3 px-(--card-padding) py-3 text-left -outline-offset-2 hover:bg-(--color-bg-hover) aria-[current=true]:bg-hanji"
    >
      <span className="min-w-0">
        <span className="block font-semibold">
          <RuleText ruleId={incident.titleRuleId} part="title" params={incident.params} />
        </span>
        <span className="block text-(length:--font-size-body-sm) text-ink-soft">
          {t(`incident.kind.${incident.kind}`)} · {formatRelative(incident.createdAt)}
        </span>
      </span>
      <LevelBadge level={incident.actionLevel} />
    </button>
  );
}
