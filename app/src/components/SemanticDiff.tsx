import type { IncidentDetail, SemanticDiffItem } from "../bindings";
import { isMessageKey, useI18n, type MessageKey } from "../lib/i18n";
import { Message } from "./Message";
import { SafeTextView } from "./SafeTextView";

function changeType(kind: string): { mark: string; label: MessageKey; className: string } {
  if (kind.endsWith("added")) {
    return { mark: "+", label: "diff.added", className: "bg-[#dcf0ea] text-teal-deep" };
  }
  if (kind.endsWith("removed")) {
    return { mark: "−", label: "diff.removed", className: "bg-[#f9dedb] text-block-deep" };
  }
  return { mark: "~", label: "diff.changed", className: "bg-[#fdebc8] text-amber-deep" };
}

function DiffItem({ item }: { item: SemanticDiffItem }) {
  const { t } = useI18n();
  const { mark, label, className } = changeType(item.kind);
  return (
    <li className="flex items-start gap-3 px-4 py-2.5">
      <span
        className={`shrink-0 rounded px-1.5 text-[13px] leading-6 font-semibold whitespace-nowrap ${className}`}
      >
        <span aria-hidden="true">{mark} </span>
        {t(label)}
      </span>
      <span>
        {isMessageKey(item.labelKey) ? (
          <Message id={item.labelKey} params={item.params} />
        ) : (
          <SafeTextView
            text={[item.labelKey, ...Object.values(item.params)].join(" · ")}
          />
        )}
      </span>
    </li>
  );
}

export function SemanticDiff({ incident }: { incident: IncidentDetail }) {
  const { t } = useI18n();
  const { semanticDiff, rawDiffPreview, rawDiffTruncated } = incident;
  if (semanticDiff.length === 0 && !rawDiffPreview) return null;
  return (
    <section>
      <h3 className="mb-2 font-bold">{t("diff.title")}</h3>
      {semanticDiff.length > 0 && (
        <ul className="divide-y divide-line rounded-lg border border-line bg-white">
          {semanticDiff.map((item, index) => (
            <DiffItem key={index} item={item} />
          ))}
        </ul>
      )}
      {rawDiffPreview && (
        <details className="mt-3">
          <summary className="w-fit font-semibold">{t("diff.raw")}</summary>
          <SafeTextView
            text={rawDiffPreview}
            variant="diff"
            truncated={rawDiffTruncated}
            className="mt-2"
          />
        </details>
      )}
    </section>
  );
}
