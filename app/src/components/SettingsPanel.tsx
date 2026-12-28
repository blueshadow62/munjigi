import { useMutation } from "@tanstack/react-query";
import { version } from "../../package.json";
import { ipc } from "../lib/ipc";
import { CircleCheck, CircleHelp, TriangleAlert, type LucideIcon } from "lucide-react";
import { useI18n } from "../lib/i18n";
import { usePatchPolicy, usePcPosture, usePolicy } from "../lib/queries";
import { LanguageSelect } from "./LanguageSelect";
import { SafeTextView } from "./SafeTextView";
import { Button, LoadError, Loading, Section } from "./ui";

export function SettingsPanel() {
  const { t } = useI18n();
  const policy = usePolicy();
  const patchPolicy = usePatchPolicy();

  return (
    <Section title={t("settings.title")}>
      <div className="divide-y divide-line rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
        <div className="flex items-center justify-between gap-4 p-(--card-padding)">
          <label htmlFor="locale">
            <span className="block font-semibold">{t("settings.language")}</span>
            <span className="text-(length:--font-size-body-sm) text-ink-soft">{t("settings.language.desc")}</span>
          </label>
          <LanguageSelect id="locale" className="field w-44! py-1 shrink-0" />
        </div>
        <VersionRow />
        {policy.isPending ? (
          <div className="px-(--card-padding)">
            <Loading />
          </div>
        ) : policy.isError ? (
          <div className="p-(--card-padding)">
            <LoadError error={policy.error} onRetry={() => void policy.refetch()} />
          </div>
        ) : (
          <>
            <div className="flex items-center justify-between gap-4 p-(--card-padding)">
              <div>
                <p id="strict-label" className="font-semibold">
                  {t("settings.strict")}
                </p>
                <p id="strict-desc" className="text-(length:--font-size-body-sm) text-ink-soft">
                  {t("settings.strict.desc")}
                </p>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={policy.data.strictMode}
                aria-labelledby="strict-label"
                aria-describedby="strict-desc"
                disabled={patchPolicy.isPending}
                onClick={() => patchPolicy.mutate({ strictMode: !policy.data.strictMode })}
                className="group grid min-h-(--control-height-default) shrink-0 place-items-center disabled:opacity-60"
              >
                {/* 모바일에서 단추 높이가 44px로 늘어도 스위치 모양이 찌그러지지 않게 그림을 안쪽에 둔다. */}
                <span className="block h-6 w-11 rounded-(--radius-pill) bg-(--color-text-muted) p-0.5 transition-colors group-aria-checked:bg-teal-deep">
                  <span className="block size-5 rounded-(--radius-pill) bg-(--color-bg-surface) transition-transform group-aria-checked:translate-x-5" />
                </span>
              </button>
            </div>
            <div className="p-(--card-padding)">
              <p className="font-semibold">{t("settings.allowed")}</p>
              {policy.data.allowedHashes.length === 0 ? (
                <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("settings.allowed.none")}</p>
              ) : (
                <ul className="mt-1 max-h-40 space-y-1 overflow-auto">
                  {policy.data.allowedHashes.map((hash) => (
                    <li key={hash} className="font-mono text-(length:--font-size-body-sm) break-all">
                      <SafeTextView text={hash} />
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </>
        )}
      </div>
    </Section>
  );
}

function VersionRow() {
  const { t } = useI18n();
  const check = useMutation({ mutationFn: ipc.checkForUpdates });
  const open = useMutation({ mutationFn: ipc.openTrustedUrl });
  const result = check.data;

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 p-(--card-padding)">
      <div>
        <p className="font-semibold">{t("settings.version")} v{version}</p>
        <div role="status" className="text-(length:--font-size-body-sm) text-ink-soft">
          {check.isError && t("settings.update.error")}
          {result && (result.updateAvailable
            ? t("settings.update.available", { version: result.latestVersion })
            : t("settings.update.latest"))}
          {open.isError && <p>{t("settings.update.openError")}</p>}
        </div>
      </div>
      <div className="flex flex-wrap gap-2">
        <Button busy={check.isPending} onClick={() => {
          open.reset();
          check.mutate();
        }}>
          {t("settings.update.check")}
        </Button>
        {result?.updateAvailable && (
          <Button busy={open.isPending} onClick={() => open.mutate(result.releaseUrl)}>
            {t("settings.update.open")}
          </Button>
        )}
      </div>
    </div>
  );
}

type PostureState = "ok" | "attention" | "unknown";
const CHECKS = ["defender", "firewall", "smartscreen", "windows_update", "disk_encryption"] as const;
const POSTURE: Record<PostureState, { icon: LucideIcon; className: string }> = {
  attention: { icon: TriangleAlert, className: "text-amber-deep" },
  unknown: { icon: CircleHelp, className: "text-ink-soft" },
  ok: { icon: CircleCheck, className: "text-teal-deep" },
};

export function PcPostureCard() {
  const { t, formatNumber } = useI18n();
  const posture = usePcPosture();
  // 백엔드가 보내지 않은 항목은 정상으로 추정하지 않고 '확인 불가'로 둔다.
  const checks = CHECKS.map((id) => {
    const value = posture.data?.[id];
    const state: PostureState = value === "ok" || value === "attention" ? value : "unknown";
    return { id, state };
  });
  const count = (state: PostureState) =>
    formatNumber(checks.filter((check) => check.state === state).length);

  return (
    <Section title={t("pc.title")}>
      {posture.isPending ? (
        <Loading />
      ) : posture.isError ? (
        <LoadError error={posture.error} onRetry={() => void posture.refetch()} />
      ) : (
        <div className="rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
          <p className="border-b border-line px-(--card-padding) py-3 font-semibold">
            {t("pc.summary", {
              attention: count("attention"),
              unknown: count("unknown"),
              ok: count("ok"),
            })}
          </p>
          <ul className="divide-y divide-line">
            {checks.map(({ id, state }) => {
              const { icon: Icon, className } = POSTURE[state];
              return (
                <li key={id} className="flex items-center justify-between gap-4 px-(--card-padding) py-2">
                  <span>{t(`pc.${id}`)}</span>
                  <span
                    className={`inline-flex shrink-0 items-center gap-1.5 font-semibold ${className}`}
                  >
                    <Icon size={16} aria-hidden="true" />
                    {t(`pc.${state}`)}
                  </span>
                </li>
              );
            })}
          </ul>
        </div>
      )}
    </Section>
  );
}
