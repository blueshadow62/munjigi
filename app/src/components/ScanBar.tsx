import { useMutation } from "@tanstack/react-query";
import { ScanSearch, X } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useI18n } from "../lib/i18n";
import { ipc } from "../lib/ipc";
import { normalizeScanInput } from "../lib/scanInput";
import { AssetDetailView } from "./AssetDetailView";
import { DeepAnalysis } from "./DeepAnalysis";
import { Button, LoadError } from "./ui";

export function ScanBar() {
  const { t } = useI18n();
  const [target, setTarget] = useState("");
  const [invalid, setInvalid] = useState(false);
  const result = useRef<HTMLDivElement>(null);
  const scan = useMutation({ mutationFn: ipc.scanTargetInput });

  useEffect(() => {
    if (scan.data) result.current?.focus();
  }, [scan.data]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const value = normalizeScanInput(target);
    setInvalid(value === null);
    if (value !== null) scan.mutate(value);
  };

  return (
    <section
      aria-labelledby="precheck-title"
      className="rounded-(--radius-card) border border-line bg-(--color-bg-surface) p-(--card-padding)"
    >
      <h2 id="precheck-title" className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
        {t("precheck.title")}
      </h2>
      <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("precheck.desc")}</p>
      <form onSubmit={submit} noValidate className="mt-3">
        <div className="flex gap-2 max-sm:flex-col">
          <input
            className="field py-1 font-mono"
            aria-label={t("precheck.label")}
            placeholder={t("precheck.label")}
            aria-invalid={invalid}
            aria-describedby="precheck-hint"
            autoComplete="off"
            spellCheck={false}
            value={target}
            disabled={scan.isPending}
            onChange={(event) => {
              setTarget(event.target.value);
              setInvalid(false);
            }}
          />
          <Button
            type="submit"
            variant="primary"
            className="shrink-0"
            busy={scan.isPending}
            disabled={target.trim() === ""}
          >
            {!scan.isPending && <ScanSearch size={17} aria-hidden="true" />}
            {scan.isPending ? t("scan.running") : t("scan.run")}
          </Button>
        </div>
        <p
          id="precheck-hint"
          role={invalid ? "alert" : undefined}
          className={`mt-1.5 text-(length:--font-size-body-sm) ${invalid ? "font-semibold text-block-deep" : "text-ink-soft"}`}
        >
          {t(invalid ? "precheck.invalid" : "precheck.hint")}
        </p>
      </form>

      {scan.isError && (
        <div className="mt-4">
          <LoadError
            error={scan.error}
            onRetry={() => scan.variables && scan.mutate(scan.variables)}
          />
        </div>
      )}

      {scan.data && (
        <div
          ref={result}
          tabIndex={-1}
          role="region"
          aria-label={t("scan.result")}
          className="mt-4 rounded-(--radius-card) border border-line bg-paper p-(--card-padding)"
        >
          <div className="mb-3 flex items-center justify-between gap-3">
            <p className="text-(length:--font-size-body-sm) font-semibold text-ink-soft">{t("scan.result")}</p>
            <button
              type="button"
              onClick={() => scan.reset()}
              aria-label={t("precheck.clear")}
              title={t("precheck.clear")}
              className="-my-1 grid size-(--control-height-default) shrink-0 place-items-center rounded-(--radius-control) hover:bg-hanji"
            >
              <X size={18} aria-hidden="true" />
            </button>
          </div>
          <AssetDetailView detail={scan.data} />
          {/* 다른 대상을 검사하면 앞 대상의 AI 의견이 남지 않도록 새로 만든다. */}
          <DeepAnalysis key={scan.submittedAt} detail={scan.data} />
        </div>
      )}
    </section>
  );
}
