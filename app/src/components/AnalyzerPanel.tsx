import { CircleCheck, CircleOff, RefreshCw } from "lucide-react";
import { pickAnalyzer, useAnalyzerStore } from "../lib/analyzer";
import { useI18n } from "../lib/i18n";
import { ipc, isDemo } from "../lib/ipc";
import { useUi } from "../lib/store";
import { useAiAnalyzers } from "../lib/queries";
import { AnalyzerName } from "./AnalyzerName";
import { SafeTextView } from "./SafeTextView";
import { Button, LoadError, Loading, Section } from "./ui";

const CLI_LINKS = new Map([
  ["claude-cli", { install: "https://code.claude.com/docs/en/overview", login: "https://claude.ai/login" }],
  ["codex-cli", { install: "https://github.com/openai/codex", login: "https://chatgpt.com/" }],
  ["antigravity-cli", { install: "https://antigravity.google/", login: "https://antigravity.google/" }],
]);

function AnalyzerLinks({ id }: { id: string }) {
  const { t } = useI18n();
  const links = CLI_LINKS.get(id);
  if (!links) return null;
  const style = "inline-flex min-h-11 min-w-11 items-center text-teal-deep underline underline-offset-2 md:min-h-8";
  return (
    <div className="flex flex-wrap gap-x-4 pl-7 text-(length:--font-size-body-sm)">
      {(["install", "login"] as const).map((key) =>
        isDemo ? (
          <a key={key} href={links[key]} target="_blank" rel="noopener noreferrer" className={style}>
            {t(`analyzers.${key}`)}
          </a>
        ) : (
          <button
            key={key}
            type="button"
            className={style}
            onClick={() => void ipc.openTrustedUrl(links[key]).catch(() =>
              useUi.getState().notify({ tone: "error", message: t("common.action_failed") })
            )}
          >
            {t(`analyzers.${key}`)}
          </button>
        )
      )}
    </div>
  );
}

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
        <fieldset id="cli-settings" className="rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
          <legend className="sr-only">{t("analyzers.choose")}</legend>
          <div className="divide-y divide-line">
            {analyzers.data.map((analyzer) => (
              <div key={analyzer.id} className="px-(--card-padding) py-3">
                <label
                  className={`flex flex-wrap items-center gap-3 ${analyzer.available ? "cursor-pointer hover:bg-(--color-bg-hover)" : ""}`}
                >
                  <input
                    type="radio"
                    name="analyzer"
                    className="size-4 shrink-0 accent-ink"
                    checked={analyzer.id === checkedId}
                    disabled={!analyzer.available}
                    onChange={() => setPreferred(analyzer.id)}
                  />
                  <span className="min-w-0 flex-1 basis-36 wrap-anywhere">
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
                <AnalyzerLinks id={analyzer.id} />
              </div>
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
