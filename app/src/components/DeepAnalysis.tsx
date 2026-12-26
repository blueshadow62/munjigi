import { useMutation } from "@tanstack/react-query";
import { Sparkles } from "lucide-react";
import type { AiAnalyzerInfo, AssetDetail, DeepAnalysisResult } from "../bindings";
import {
  buildAnalysisSummary,
  pickAnalyzer,
  promptSafeName,
  useAnalyzerStore,
} from "../lib/analyzer";
import { useI18n } from "../lib/i18n";
import { ipc } from "../lib/ipc";
import { useAiAnalyzers } from "../lib/queries";
import { useUi } from "../lib/store";
import { AnalyzerName } from "./AnalyzerName";
import { SafeTextView } from "./SafeTextView";
import { Button, LevelBadge, LoadError, Loading } from "./ui";

/** 백엔드는 결론 줄을 찾지 못해도 info를 돌려준다. 그 값을 '문제 없음'으로 보이지 않게 가려낸다. */
const hasClearVerdict = ({ verdict, explanation }: DeepAnalysisResult) =>
  verdict !== "info" || /VERDICT:\s*SAFE/i.test(explanation);

function Opinion({ result }: { result: DeepAnalysisResult }) {
  const { t, formatDate } = useI18n();
  return (
    <div role="status" className="mt-4">
      <div className="mb-2 flex flex-wrap items-center gap-2">
        <span className="font-semibold">{t("deep.opinion")}</span>
        {hasClearVerdict(result) ? (
          <LevelBadge level={result.verdict} />
        ) : (
          <span className="text-(length:--font-size-body-sm) font-semibold text-amber-deep">{t("deep.unclear")}</span>
        )}
        <span className="text-(length:--font-size-body-sm) text-ink-soft">
          <AnalyzerName id={result.analyzerId} /> · {formatDate(result.analyzedAt)}
        </span>
      </div>
      <SafeTextView text={result.explanation} variant="block" />
      <p className="mt-1.5 text-(length:--font-size-body-sm) text-ink-soft">{t("deep.caution")}</p>
    </div>
  );
}

function Runner({ analyzer, detail }: { analyzer: AiAnalyzerInfo; detail: AssetDetail }) {
  const { t, locale } = useI18n();
  const analysis = useMutation({
    mutationFn: () =>
      ipc.deepAnalyzeWithAi({
        analyzerId: analyzer.id,
        assetName: promptSafeName(detail.summary.name),
        summaryText: buildAnalysisSummary(detail),
        locale,
      }),
  });
  return (
    <>
      <div className="mt-3 flex flex-wrap items-center gap-x-3 gap-y-2">
        <Button busy={analysis.isPending} onClick={() => analysis.mutate()}>
          {!analysis.isPending && <Sparkles size={16} aria-hidden="true" />}
          {t(analysis.isPending ? "deep.running" : analysis.data ? "deep.again" : "deep.run")}
        </Button>
        <span className="text-(length:--font-size-body-sm) text-ink-soft">
          {t("deep.using")}: <AnalyzerName id={analyzer.id} fallback={analyzer.displayName} />
        </span>
      </div>
      {analysis.isError && (
        <div className="mt-3">
          <LoadError error={analysis.error} onRetry={() => analysis.mutate()} />
        </div>
      )}
      {analysis.data && <Opinion result={analysis.data} />}
    </>
  );
}

/** 선택 기능. 단추를 누를 때에 한해 구독 중인 AI에 검사 요약을 보낸다. */
export function DeepAnalysis({ detail }: { detail: AssetDetail }) {
  const { t } = useI18n();
  const go = useUi((state) => state.go);
  const analyzers = useAiAnalyzers();
  const preferredId = useAnalyzerStore((state) => state.preferredId);
  const analyzer = pickAnalyzer(analyzers.data ?? [], preferredId);

  return (
    <section className="mt-(--section-gap) border-t border-line pt-4">
      <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("deep.title")}</h3>
      <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("deep.desc")}</p>
      {analyzers.isPending ? (
        <Loading />
      ) : analyzers.isError ? (
        <div className="mt-3">
          <LoadError error={analyzers.error} onRetry={() => void analyzers.refetch()} />
        </div>
      ) : analyzer ? (
        <Runner key={analyzer.id} analyzer={analyzer} detail={detail} />
      ) : (
        <div className="mt-3 flex flex-wrap items-center gap-3">
          <p>{t(preferredId === null ? "deep.none" : "deep.preferred_missing")}</p>
          <Button onClick={() => go("logs")}>{t("deep.open_settings")}</Button>
        </div>
      )}
    </section>
  );
}
