import { CircleCheck, EyeOff, KeyRound, TriangleAlert } from "lucide-react";
import { useState } from "react";
import type { ExposedSecret, RedactionResult } from "../bindings";
import { useI18n } from "../lib/i18n";
import { useAtrRuleCount, useExposedSecrets, useRedactSecrets } from "../lib/queries";
import { SafeTextView } from "./SafeTextView";
import { Button, LoadError, Loading, Section } from "./ui";

function groupByFile(secrets: ExposedSecret[]) {
  const files = new Map<string, ExposedSecret[]>();
  for (const secret of secrets) {
    files.set(secret.filePath, [...(files.get(secret.filePath) ?? []), secret]);
  }
  return [...files];
}

export function SecretsPanel() {
  const { t, formatDate, formatNumber } = useI18n();
  const scan = useExposedSecrets();
  const redact = useRedactSecrets();
  // 백업에는 원래 키가 들어 있어 위치를 알아야 지울 수 있다. 알림이 사라진 뒤에도 보이게 둔다.
  const [backups, setBackups] = useState<RedactionResult[]>([]);
  const files = groupByFile(scan.data ?? []);

  return (
    <Section
      title={t("secrets.title")}
      description={t("secrets.desc")}
      action={
        <Button busy={scan.isFetching} disabled={redact.isPending} onClick={() => void scan.refetch()}>
          {!scan.isFetching && <KeyRound size={16} aria-hidden="true" />}
          {t(scan.data ? "secrets.again" : "secrets.run")}
        </Button>
      }
    >
      <div className="divide-y divide-line rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
        {scan.isError ? (
          <div className="p-(--card-padding)">
            <LoadError error={scan.error} onRetry={() => void scan.refetch()} />
          </div>
        ) : !scan.data ? (
          <div className="px-(--card-padding)">
            {scan.isFetching ? (
              <Loading />
            ) : (
              <p className="py-4 text-ink-soft">{t("secrets.idle")}</p>
            )}
          </div>
        ) : (
          <>
            <div className="flex flex-wrap items-center justify-between gap-x-4 px-(--card-padding) py-3">
              <p role="status" className="flex items-center gap-1.5 font-semibold">
                {files.length === 0 ? (
                  <>
                    <CircleCheck size={17} className="shrink-0 text-teal-deep" aria-hidden="true" />
                    {t("secrets.none")}
                  </>
                ) : (
                  <>
                    <TriangleAlert
                      size={17}
                      className="shrink-0 text-amber-deep"
                      aria-hidden="true"
                    />
                    {t("secrets.found", { n: formatNumber(scan.data.length) })}
                  </>
                )}
              </p>
              <p className="text-(length:--font-size-body-sm) text-ink-soft">
                {t("home.last_check")}: {formatDate(new Date(scan.dataUpdatedAt).toISOString())}
              </p>
            </div>
            {files.map(([filePath, secrets]) => (
              <div key={filePath} className="p-(--card-padding)">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <h3 className="min-w-0 font-mono text-(length:--font-size-body-sm) font-semibold break-all">
                    <SafeTextView text={filePath} />
                  </h3>
                  <Button
                    disabled={redact.isPending || scan.isFetching}
                    busy={redact.isPending && redact.variables === filePath}
                    aria-describedby="secrets-note"
                    onClick={() =>
                      redact.mutate(filePath, {
                        onSuccess: (result) => setBackups((list) => [result, ...list]),
                      })
                    }
                  >
                    {!(redact.isPending && redact.variables === filePath) && (
                      <EyeOff size={16} aria-hidden="true" />
                    )}
                    {t("secrets.redact")}
                  </Button>
                </div>
                <ul className="mt-2 space-y-2">
                  {secrets.map((secret) => (
                    <li key={secret.id} className="text-(length:--font-size-body-sm)">
                      <span className="font-semibold">
                        <SafeTextView text={secret.secretKind} />
                      </span>
                      <span className="text-ink-soft">
                        {" · "}
                        {t("incident.where_line", { line: secret.line })}
                      </span>
                      <SafeTextView
                        text={secret.maskedPreview}
                        className="block font-mono text-(length:--font-size-body-sm) break-all"
                      />
                    </li>
                  ))}
                </ul>
              </div>
            ))}
            {files.length > 0 && (
              <p id="secrets-note" className="bg-hanji px-(--card-padding) py-3 text-(length:--font-size-body-sm)">
                {t("secrets.note")}
              </p>
            )}
          </>
        )}
        {backups.length > 0 && (
          <div className="px-(--card-padding) py-3 text-(length:--font-size-body-sm)">
            <ul className="space-y-1">
              {backups.map((backup) => (
                <li key={backup.backupPath}>
                  {t("secrets.backup", { n: formatNumber(backup.redactedCount) })}
                  {": "}
                  <SafeTextView
                    text={backup.backupPath}
                    className="font-mono text-(length:--font-size-body-sm) break-all"
                  />
                </li>
              ))}
            </ul>
            <p className="mt-1.5 font-semibold">{t("secrets.backup_note")}</p>
          </div>
        )}
        <p className="px-(--card-padding) py-3 text-(length:--font-size-body-sm) text-ink-soft">{t("secrets.scope")}</p>
      </div>
    </Section>
  );
}

export function EngineInfo() {
  const { t, formatNumber } = useI18n();
  const count = useAtrRuleCount();
  return (
    <footer className="border-t border-line pt-4 text-(length:--font-size-body-sm) text-ink-soft">
      <h2 className="sr-only">{t("engine.title")}</h2>
      <p className="font-semibold text-ink">
        {count.isPending
          ? t("common.loading")
          : count.isError
            ? t("engine.atr_failed")
            : t("engine.atr", { n: formatNumber(count.data) })}
      </p>
      <p>{t("engine.atr.desc")}</p>
    </footer>
  );
}
