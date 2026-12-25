import { CircleCheck, CircleHelp, TriangleAlert, type LucideIcon } from "lucide-react";
import { useI18n } from "../lib/i18n";
import { usePatchPolicy, usePcPosture, usePolicy } from "../lib/queries";
import { LanguageSelect } from "./LanguageSelect";
import { SafeTextView } from "./SafeTextView";
import { LoadError, Loading, Section } from "./ui";

export function SettingsPanel() {
  const { t } = useI18n();
  const policy = usePolicy();
  const patchPolicy = usePatchPolicy();

  return (
    <Section title={t("settings.title")}>
      <div className="divide-y divide-line rounded-xl border border-line bg-white">
        <div className="flex items-center justify-between gap-5 px-5 py-4">
          <label htmlFor="locale">
            <span className="block font-semibold">{t("settings.language")}</span>
            <span className="text-sm text-ink-soft">{t("settings.language.desc")}</span>
          </label>
          <LanguageSelect id="locale" className="field w-36! shrink-0" />
        </div>
        {policy.isPending ? (
          <div className="px-5">
            <Loading />
          </div>
        ) : policy.isError ? (
          <div className="p-5">
            <LoadError error={policy.error} onRetry={() => void policy.refetch()} />
          </div>
        ) : (
          <>
            <div className="flex items-center justify-between gap-5 px-5 py-4">
              <div>
                <p id="strict-label" className="font-semibold">
                  {t("settings.strict")}
                </p>
                <p id="strict-desc" className="text-sm text-ink-soft">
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
                className="group h-7 w-12 shrink-0 rounded-full bg-[#6d7680] p-1 transition-colors disabled:opacity-60 aria-checked:bg-teal-deep"
              >
                <span className="block size-5 rounded-full bg-white transition-transform group-aria-checked:translate-x-5" />
              </button>
            </div>
            <div className="px-5 py-4">
              <p className="font-semibold">{t("settings.allowed")}</p>
              {policy.data.allowedHashes.length === 0 ? (
                <p className="text-sm text-ink-soft">{t("settings.allowed.none")}</p>
              ) : (
                <ul className="mt-1 max-h-40 space-y-1 overflow-auto">
                  {policy.data.allowedHashes.map((hash) => (
                    <li key={hash} className="font-mono text-[13px] break-all">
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
        <div className="rounded-xl border border-line bg-white">
          <p className="border-b border-line px-5 py-3 font-semibold">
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
                <li key={id} className="flex items-center justify-between gap-4 px-5 py-2.5">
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
