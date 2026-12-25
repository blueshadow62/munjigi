import { useEffect, useRef } from "react";
import { useI18n } from "../lib/i18n";
import { SafeTextView } from "./SafeTextView";
import { Button } from "./ui";

/** 되돌릴 수 없는 삭제를 실행하기 전의 2차 확인. 처음 초점은 취소에 둔다. */
export function DeleteDialog({
  name,
  path,
  shared = false,
  busy,
  onConfirm,
  onClose,
}: {
  name: string;
  path: string;
  shared?: boolean;
  busy: boolean;
  onConfirm: () => void;
  onClose: () => void;
}) {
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
      role="alertdialog"
      aria-labelledby="delete-title"
      aria-describedby="delete-body"
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
      className="m-auto w-[min(480px,calc(100vw-32px))] rounded-xl bg-paper p-6 text-ink shadow-xl"
    >
      <h2 id="delete-title" className="text-xl font-bold">
        {t("delete.title")}
      </h2>
      <div id="delete-body" className="mt-2 space-y-3">
        <p>{t("delete.body")}</p>
        <div className="rounded-lg border border-line bg-white px-4 py-3">
          <p className="font-semibold">
            <SafeTextView text={name} />
          </p>
          <SafeTextView text={path} className="font-mono text-[13px] text-ink-soft" />
        </div>
        {shared && <p className="font-semibold">{t("manage.shared")}</p>}
      </div>
      <div className="mt-5 flex justify-end gap-2">
        <Button autoFocus disabled={busy} onClick={onClose}>
          {t("common.cancel")}
        </Button>
        <Button variant="danger" busy={busy} onClick={onConfirm}>
          {t("delete.confirm")}
        </Button>
      </div>
    </dialog>
  );
}
