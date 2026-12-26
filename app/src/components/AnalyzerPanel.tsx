import { CircleCheck, CircleOff, RefreshCw } from "lucide-react";
import { pickAnalyzer, useAnalyzerStore } from "../lib/analyzer";
import { useI18n } from "../lib/i18n";
import { useAiAnalyzers } from "../lib/queries";
import { AnalyzerName } from "./AnalyzerName";
import { SafeTextView } from "./SafeTextView";
import { Button, LoadError, Loading, Section } from "./ui";

export function AnalyzerPanel() {
  const { t } = useI18n();
  const analyzers = useAiAnalyzers();
  const { preferredId, setPreferred } = useAnalyzerStore();
  const effective = pickAnalyzer(analyzers.data ?? [], preferredId);
  const checkedId = preferredId ?? effective?.id;

  return (
    <Section
      title={t("analyzers.title")}
      description={t("analyzers.desc")}
      action={
        <Button busy={analyzers.isFetching} onClick={() => void analyzers.refetch()}>
          {!analyzers.isFetching && <RefreshCw size={16} aria-hidden="true" />}
          {t("analyzers.refresh")}
        </Button>
      }
    >
      {analyzers.isPending ? (
        <Loading />
      ) : analyzers.isError ? (
        <LoadError error={analyzers.error} onRetry={() => void analyzers.refetch()} />
      ) : (
        <fieldset className="rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
          <legend className="sr-only">{t("analyzers.choose")}</legend>
          <div className="divide-y divide-line">
            {analyzers.data.map((analyzer) => (
              <label
                key={analyzer.id}
                className={`flex items-center gap-3 px-(--card-padding) py-3 ${analyzer.available ? "cursor-pointer hover:bg-(--color-bg-hover)" : ""}`}
              >
                <input
                  type="radio"
                  name="analyzer"
                  className="size-4 shrink-0 accent-ink"
                  checked={analyzer.id === checkedId}
                  disabled={!analyzer.available}
                  onChange={() => setPreferred(analyzer.id)}
                />
                <span className="min-w-0 flex-1">
                  <span className="font-semibold">
                    <AnalyzerName id={analyzer.id} fallback={analyzer.displayName} />
                  </span>
                  {analyzer.id === effective?.id && (
                    <span className="ml-2 text-(length:--font-size-body-sm) text-ink-soft">{t("analyzers.default")}</span>
                  )}
                  {analyzer.version && (
                    <span className="block text-(length:--font-size-body-sm) text-ink-soft">
                      {t("analyzers.version")}:{" "}
                      <SafeTextView text={analyzer.version} className="font-mono text-(length:--font-size-body-sm)" />
                    </span>
                  )}
                </span>
                {analyzer.available ? (
                  <span className="inline-flex shrink-0 items-center gap-1.5 font-semibold text-teal-deep">
                    <CircleCheck size={16} aria-hidden="true" />
                    {t("analyzers.available")}
                  </span>
                ) : (
                  <span className="inline-flex shrink-0 items-center gap-1.5 text-ink-soft">
                    <CircleOff size={16} aria-hidden="true" />
                    {t("analyzers.missing")}
                  </span>
                )}
              </label>
            ))}
          </div>
          <p className="border-t border-line px-(--card-padding) py-3 text-(length:--font-size-body-sm) text-ink-soft">
            {t(effective || preferredId === null ? "analyzers.note" : "deep.preferred_missing")}
          </p>
        </fieldset>
      )}
    </Section>
  );
}
