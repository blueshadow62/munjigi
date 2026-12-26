import { Check, Copy, TriangleAlert } from "lucide-react";
import { useI18n } from "../lib/i18n";
import { useUi } from "../lib/store";

/** 백엔드는 해시가 없을 때 'config-entry', 'unreadable' 같은 표시값을 보낸다. */
export const isRealHash = (hash: string) => /^[0-9a-f]{64}$/i.test(hash);
// npm 저장소는 SHA-1(40자) 값을 준다. 승인에는 쓰지 않고 보여 주기만 한다.
const isShownHash = (hash: string) => isRealHash(hash) || /^[0-9a-f]{40}$/i.test(hash);

function HashRow({ label, hash }: { label: string; hash: string }) {
  const { t } = useI18n();
  const notify = useUi((state) => state.notify);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(hash);
      notify({ tone: "info", message: t("common.copied") });
    } catch {
      notify({ tone: "error", message: t("common.copy_failed") });
    }
  };
  return (
    <div className="flex items-start gap-3">
      <dt className="w-20 shrink-0 pt-0.5 text-(length:--font-size-body-sm) text-ink-soft">{label}</dt>
      <dd className="min-w-0 flex-1 font-mono text-(length:--font-size-body-sm) leading-6 break-all">{hash}</dd>
      <button
        type="button"
        onClick={copy}
        aria-label={`${t("common.copy")}: ${label}`}
        title={t("common.copy")}
        className="-my-1 grid size-(--control-height-default) shrink-0 place-items-center rounded-(--radius-control) hover:bg-hanji"
      >
        <Copy size={15} aria-hidden="true" />
      </button>
    </div>
  );
}

export function HashPanel({ current, approved }: { current: string; approved: string | null }) {
  const { t } = useI18n();
  if (!isShownHash(current)) return <p className="text-ink-soft">{t("hash.unavailable")}</p>;
  return (
    <>
      <dl className="space-y-1">
        <HashRow label={t("hash.current")} hash={current} />
        {approved && approved !== current && (
          <HashRow label={t("hash.approved")} hash={approved} />
        )}
      </dl>
      <p className="mt-2 flex items-center gap-1.5 text-(length:--font-size-body-sm) font-semibold">
        {approved === null ? (
          t("hash.never")
        ) : approved === current ? (
          <>
            <Check size={16} className="text-teal-deep" aria-hidden="true" />
            {t("hash.same")}
          </>
        ) : (
          <>
            <TriangleAlert size={16} className="text-amber-deep" aria-hidden="true" />
            {t("hash.changed")}
          </>
        )}
      </p>
    </>
  );
}
