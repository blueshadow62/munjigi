import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useI18n } from "../lib/i18n";
import { Button } from "./ui";

/** 하단 저작권 줄 옆의 작은 '이용 안내' 단추. 누르면 앱 안 대화상자를 연다. */
export function UsageNotice() {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
        className="underline underline-offset-4"
      >
        {t("usage.link")}
      </button>
      {/* 어두운 영역의 초점 색을 물려받지 않도록 body에 띄운다. */}
      {open && createPortal(<UsageDialog onClose={() => setOpen(false)} />, document.body)}
    </>
  );
}

function UsageDialog({ onClose }: { onClose: () => void }) {
  const { t } = useI18n();
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="usage-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      className="m-auto max-h-[calc(100dvh-2*var(--space-200))] w-[calc(100vw-2*var(--space-200))] max-w-lg overflow-y-auto rounded-(--radius-card) bg-paper p-6 text-left text-(length:--font-size-body) text-ink shadow-(--shadow-md)"
    >
      <h2 id="usage-title" className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
        {t("usage.title")}
      </h2>
      <div className="mt-2 space-y-3">
        <p className="font-semibold">
          © 2026 blueshadow62 · Munjigi
          <br />
          {t("usage.license")}
        </p>
        <p>{t("usage.allowed")}</p>
        <p>{t("usage.conditions")}</p>
        <p>{t("usage.disclaimer")}</p>
        <div className="text-(length:--font-size-body-sm) text-ink-soft">
          <p>{t("usage.source")}</p>
          <p className="font-mono break-all select-text">https://github.com/blueshadow62/munjigi</p>
          <p className="mt-2">{t("usage.third_party")}</p>
        </div>
        <h3 className="font-semibold">{t("usage.privacy_title")}</h3>
        <p>{t("usage.privacy_local")}</p>
        <p>{t("usage.privacy_ai")}</p>
        <div className="text-(length:--font-size-body-sm) text-ink-soft">
          <p>{t("usage.privacy_full")}</p>
          <p className="font-mono break-all select-text">
            https://github.com/blueshadow62/munjigi/blob/main/PRIVACY.md
          </p>
        </div>
      </div>
      <div className="mt-4 flex justify-end">
        <Button autoFocus onClick={onClose}>
          {t("common.close")}
        </Button>
      </div>
    </dialog>
  );
}
