import { Archive, Trash2 } from "lucide-react";
import { useState } from "react";
import type { AssetDetail, AssetSummary } from "../bindings";
import { useI18n } from "../lib/i18n";
import { useDeleteAsset, useQuarantineAsset } from "../lib/queries";
import { DeleteDialog } from "./DeleteDialog";
import { Button } from "./ui";

/** 백엔드(`quarantine.rs`)가 옮길 수 있는 항목: 스킬 폴더와 Claude Desktop의 MCP 설정 */
const canManage = ({ kind, hostAgent }: AssetSummary) =>
  kind === "skill" || (kind === "mcp_server" && hostAgent === "claude-desktop");

export function AssetActions({ detail }: { detail: AssetDetail }) {
  const { t } = useI18n();
  const { summary } = detail;
  const quarantine = useQuarantineAsset();
  const remove = useDeleteAsset();
  const [confirming, setConfirming] = useState(false);
  const supported = canManage(summary);
  const shared = summary.hostAgent === "shared-agents";

  return (
    <section className="mt-(--section-gap) border-t border-line pt-4">
      <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("manage.title")}</h3>
      <p id="manage-desc" className="text-(length:--font-size-body-sm) text-ink-soft">
        {t(supported ? "manage.desc" : "manage.unsupported")}
      </p>
      {supported && shared && <p className="text-(length:--font-size-body-sm) font-semibold">{t("manage.shared")}</p>}
      <div className="mt-3 flex flex-wrap gap-2">
        <Button
          aria-describedby="manage-desc"
          disabled={!supported || remove.isPending}
          busy={quarantine.isPending}
          onClick={() => quarantine.mutate(summary.id)}
        >
          {!quarantine.isPending && <Archive size={16} aria-hidden="true" />}
          {t("manage.quarantine")}
        </Button>
        <Button
          variant="danger"
          aria-describedby="manage-desc"
          disabled={!supported || quarantine.isPending}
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
  );
}
