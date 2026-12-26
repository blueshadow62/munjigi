import { Pin, ShieldCheck, TriangleAlert } from "lucide-react";
import type { AssetSummary } from "../bindings";
import { useI18n } from "../lib/i18n";
import { useApproveAsset } from "../lib/queries";
import { isRealHash } from "./HashPanel";
import { Button } from "./ui";

type State = "none" | "pinned" | "changed";
const FRAMES: Record<State, string> = {
  none: "border-line bg-(--color-bg-surface)",
  pinned: "border-teal bg-(--color-bg-surface)",
  changed: "border-amber bg-hanji",
};

function stateOf({ approvedHash, contentHash }: AssetSummary): State {
  if (approvedHash === null) return "none";
  return approvedHash === contentHash ? "pinned" : "changed";
}

export function ApprovalPanel({ summary }: { summary: AssetSummary }) {
  const { t } = useI18n();
  const approve = useApproveAsset();
  const { id, kind, contentHash, approvedHash } = summary;
  // 백엔드는 스킬 폴더에 한해 승인 해시를 다시 읽는다. 다른 종류는 승인해도 효과가 없다.
  const canApprove = kind === "skill" && isRealHash(contentHash);
  if (!canApprove && approvedHash === null) return null;
  const state = stateOf(summary);

  return (
    <section className={`rounded-(--radius-card) border px-(--card-padding) py-3 ${FRAMES[state]}`}>
      <h3 className="sr-only">{t("approval.title")}</h3>
      <p role="status" className="flex items-start gap-1.5 font-semibold">
        {state === "pinned" && (
          <ShieldCheck size={18} className="mt-0.5 shrink-0 text-teal-deep" aria-hidden="true" />
        )}
        {state === "changed" && (
          <TriangleAlert size={18} className="mt-0.5 shrink-0 text-amber-deep" aria-hidden="true" />
        )}
        <span className={state === "pinned" ? "text-teal-deep" : ""}>{t(`approval.${state}`)}</span>
      </p>
      <p className="mt-0.5 text-(length:--font-size-body-sm) text-ink-soft">{t(`approval.${state}.desc`)}</p>
      {state !== "pinned" && canApprove && (
        <>
          <Button
            className="mt-3"
            busy={approve.isPending}
            aria-describedby="approval-note"
            onClick={() => approve.mutate({ assetId: id, contentHash })}
          >
            {!approve.isPending && <Pin size={16} aria-hidden="true" />}
            {t("approval.run")}
          </Button>
          <p id="approval-note" className="mt-1.5 text-(length:--font-size-body-sm) text-ink-soft">
            {t("approval.note")}
          </p>
        </>
      )}
    </section>
  );
}
