import { CircleCheck, TriangleAlert, X } from "lucide-react";
import { useEffect } from "react";
import { useI18n } from "../lib/i18n";
import { useUi } from "../lib/store";
import { SafeTextView } from "./SafeTextView";

export function Toaster() {
  const { t } = useI18n();
  const toast = useUi((state) => state.toast);
  const dismiss = useUi((state) => state.dismissToast);

  useEffect(() => {
    // 오류는 읽기 전에 사라지지 않도록 직접 닫을 때까지 둔다.
    if (!toast || toast.tone === "error") return;
    const timer = setTimeout(dismiss, 4000);
    return () => clearTimeout(timer);
  }, [toast, dismiss]);

  return (
    <div role="status" className="fixed right-(--grid-margin) bottom-(--grid-margin) z-20 max-w-sm max-sm:left-(--grid-margin)">
      {toast && (
        <div className="on-ink flex items-start gap-2 rounded-(--radius-card) bg-ink px-(--card-padding) py-3 text-white shadow-(--shadow-md)">
          {toast.tone === "error" ? (
            <TriangleAlert size={18} className="mt-0.5 shrink-0 text-amber" aria-hidden="true" />
          ) : (
            <CircleCheck size={18} className="mt-0.5 shrink-0" aria-hidden="true" />
          )}
          <div className="min-w-0 flex-1">
            <p className="font-semibold">{toast.message}</p>
            {toast.detail && (
              <SafeTextView text={toast.detail} className="font-mono text-(length:--font-size-body-sm) opacity-85" />
            )}
          </div>
          <button type="button" onClick={dismiss} aria-label={t("common.close")} className="-my-1 -mr-2 grid size-(--control-height-default) shrink-0 place-items-center">
            <X size={18} aria-hidden="true" />
          </button>
        </div>
      )}
    </div>
  );
}
