import { ArchiveRestore, Trash2 } from "lucide-react";
import { useState } from "react";
import type { QuarantineEntry } from "../bindings";
import { useI18n } from "../lib/i18n";
import { useDeleteQuarantined, useQuarantined, useRestoreQuarantined } from "../lib/queries";
import { AgentName } from "./AgentName";
import { DeleteDialog } from "./DeleteDialog";
import { SafeTextView } from "./SafeTextView";
import { Button, Empty, LoadError, Loading } from "./ui";

function QuarantineRow({ entry }: { entry: QuarantineEntry }) {
  const { t, formatDate } = useI18n();
  const restore = useRestoreQuarantined();
  const remove = useDeleteQuarantined();
  const [confirming, setConfirming] = useState(false);
  return (
    <li className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 p-(--card-padding)">
      <div className="min-w-64 flex-1">
        <p className="font-semibold">
          <SafeTextView text={entry.name} />
        </p>
        <p className="text-(length:--font-size-body-sm) text-ink-soft">
          {t(`kind.${entry.kind}`)} · <AgentName id={entry.hostAgent} /> ·{" "}
          {t("quarantine.when")}: {formatDate(entry.quarantinedAt)}
        </p>
        <p className="text-(length:--font-size-body-sm) text-ink-soft">
          {t("quarantine.path")}:{" "}
          <SafeTextView text={entry.originalPath} className="font-mono text-(length:--font-size-body-sm)" />
        </p>
      </div>
      <div className="flex flex-wrap gap-2">
        <Button
          busy={restore.isPending}
          disabled={remove.isPending}
          onClick={() => restore.mutate(entry.id)}
        >
          {!restore.isPending && <ArchiveRestore size={16} aria-hidden="true" />}
          {t("quarantine.restore")}
        </Button>
        <Button
          variant="danger"
          disabled={restore.isPending}
          onClick={() => setConfirming(true)}
        >
          <Trash2 size={16} aria-hidden="true" />
          {t("manage.delete")}
        </Button>
      </div>
      {confirming && (
        <DeleteDialog
          name={entry.name}
          path={entry.originalPath}
          busy={remove.isPending}
          onClose={() => setConfirming(false)}
          onConfirm={() => remove.mutate(entry.id, { onSettled: () => setConfirming(false) })}
        />
      )}
    </li>
  );
}

export function QuarantineList() {
  const { t } = useI18n();
  const quarantined = useQuarantined();
  if (quarantined.isPending) return <Loading />;
  if (quarantined.isError) {
    return <LoadError error={quarantined.error} onRetry={() => void quarantined.refetch()} />;
  }
  if (quarantined.data.length === 0) {
    return <Empty title={t("quarantine.empty")} body={t("quarantine.empty_body")} />;
  }
  return (
    <>
      <p className="mb-3 text-ink-soft">{t("quarantine.desc")}</p>
      <ul className="divide-y divide-line overflow-hidden rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
        {quarantined.data.map((entry) => (
          <QuarantineRow key={entry.id} entry={entry} />
        ))}
      </ul>
    </>
  );
}
