import { Archive, Globe, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import type { AssetDetail, AssetSummary } from "../bindings";
import { useI18n } from "../lib/i18n";
import { useDeleteAsset, usePromoteSkill, useQuarantineAsset } from "../lib/queries";
import { DeleteDialog } from "./DeleteDialog";
import { SafeTextView } from "./SafeTextView";
import { Button } from "./ui";

/** 백엔드(`quarantine.rs`)가 옮길 수 있는 항목: 스킬 폴더와 Claude Desktop의 MCP 설정 */
const canManage = ({ kind, hostAgent }: AssetSummary) =>
  kind === "skill" || (kind === "mcp_server" && hostAgent === "claude-desktop");

export function AssetActions({ detail }: { detail: AssetDetail }) {
  const { t } = useI18n();
  const { summary } = detail;
  const promote = usePromoteSkill();
  const dialog = useRef<HTMLDialogElement>(null);
  const submit = (copyOnly: boolean) => {
    dialog.current?.close();
    promote.mutate({ assetId: summary.id, copyOnly });
  };
  const quarantine = useQuarantineAsset();
  const remove = useDeleteAsset();
  const [confirming, setConfirming] = useState(false);
  const supported = canManage(summary);
  const shared = summary.hostAgent === "shared-agents";

  return (
    <>
      {summary.kind === "skill" && !shared && (
        <div className="mt-(--section-gap)">
          <Button
            busy={promote.isPending}
            disabled={quarantine.isPending || remove.isPending}
            aria-haspopup="dialog"
            onClick={() => dialog.current?.showModal()}
          >
            {!promote.isPending && <Globe size={16} aria-hidden="true" />}
            {t("promote.title")}
          </Button>
          <dialog
            ref={dialog}
            aria-labelledby="promote-title"
            aria-describedby="promote-desc"
            className="m-auto w-[calc(100vw-2*var(--space-200))] max-w-lg rounded-(--radius-card) border border-line bg-paper p-(--section-gap) text-ink shadow-(--shadow-md)"
          >
            <h2 id="promote-title" className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
              {t("promote.title")}
            </h2>
            <div id="promote-desc" className="mt-(--space-150) space-y-(--space-150)">
              <p>{t("promote.desc")}</p>
              <div className="flex flex-col gap-(--space-050) rounded-(--radius-control) border border-line bg-(--color-bg-surface) p-(--card-padding) font-mono text-(length:--font-size-body-sm)">
                <SafeTextView text={detail.sourceLabel} />
                <span aria-hidden="true">↓</span>
                <SafeTextView text={"~/.agents/skills/" + summary.name} />
              </div>
            </div>
            <div className="mt-(--section-gap) flex flex-wrap justify-end gap-(--space-100)">
              <Button onClick={() => dialog.current?.close()}>{t("common.cancel")}</Button>
              <Button onClick={() => submit(true)}>{t("promote.copy")}</Button>
              <Button variant="primary" onClick={() => submit(false)}>{t("promote.move")}</Button>
            </div>
          </dialog>
        </div>
      )}
      <section className="mt-(--section-gap) border-t border-line pt-4">
        <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("manage.title")}</h3>
        <p id="manage-desc" className="text-(length:--font-size-body-sm) text-ink-soft">
          {t(supported ? "manage.desc" : "manage.unsupported")}
        </p>
        {supported && shared && <p className="text-(length:--font-size-body-sm) font-semibold">{t("manage.shared")}</p>}
        <div className="mt-3 flex flex-wrap gap-2">
          <Button
            aria-describedby="manage-desc"
            disabled={!supported || promote.isPending || remove.isPending}
            busy={quarantine.isPending}
            onClick={() => quarantine.mutate(summary.id)}
          >
            {!quarantine.isPending && <Archive size={16} aria-hidden="true" />}
            {t("manage.quarantine")}
          </Button>
          <Button
            variant="danger"
            aria-describedby="manage-desc"
            disabled={!supported || promote.isPending || quarantine.isPending}
            onClick={() => setConfirming(true)}
          >
            <Trash2 size={16} aria-hidden="true" />
            {t("manage.delete")}
          </Button>
        </div>
        {confirming && (
          <DeleteDialog
            name={summary.name}
            path={detail.sourceLabel}
            shared={shared}
            busy={remove.isPending}
            onClose={() => setConfirming(false)}
            onConfirm={() =>
              remove.mutate(summary.id, { onSettled: () => setConfirming(false) })
            }
          />
        )}
      </section>
    </>
  );
}
