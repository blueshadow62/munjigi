import { useState } from "react";
import type { IncidentResolution, IncidentSummary } from "../bindings";
import { useI18n, type MessageKey } from "../lib/i18n";
import { features } from "../lib/ipc";
import { useResolveIncident } from "../lib/queries";
import { isRealHash } from "./HashPanel";
import { Button } from "./ui";

const ACTIONS: ReadonlyArray<{
  resolution: IncidentResolution;
  label: MessageKey;
  description: MessageKey;
}> = [
  {
    resolution: "allow_this_version",
    label: "dialog.allow_this_version",
    description: "resolve.allow.desc",
  },
  {
    resolution: "block_and_quarantine",
    label: "dialog.block_quarantine",
    description: "resolve.block.desc",
  },
  { resolution: "rollback", label: "dialog.rollback", description: "resolve.rollback.desc" },
  { resolution: "dismiss", label: "dialog.dismiss", description: "resolve.dismiss.desc" },
];

function unavailableReason(
  resolution: IncidentResolution,
  incident: IncidentSummary,
): MessageKey | null {
  if (!features.resolutions.has(resolution)) return "resolve.unavailable.unsupported";
  switch (resolution) {
    case "allow_this_version":
      return isRealHash(incident.contentHash) ? null : "resolve.unavailable.allow";
    case "block_and_quarantine":
      return incident.assetId ? null : "resolve.unavailable.block";
    case "rollback":
      return incident.kind === "hash_changed" || incident.kind === "config_modified"
        ? null
        : "resolve.unavailable.rollback";
    case "dismiss":
      return null;
  }
}

export function ResolveActions({ incident }: { incident: IncidentSummary }) {
  const { t } = useI18n();
  const resolve = useResolveIncident();
  const [choice, setChoice] = useState<IncidentResolution | null>(null);
  const chosen = ACTIONS.find((action) => action.resolution === choice);

  if (incident.resolved) return <p className="font-semibold">{t("resolve.already")}</p>;

  if (chosen) {
    return (
      <div role="group" aria-labelledby="confirm-text" className="rounded-(--radius-card) bg-hanji p-4">
        <p id="confirm-text">{t(chosen.description)}</p>
        <div className="mt-3 flex flex-wrap gap-2">
          <Button
            autoFocus
            variant={chosen.resolution === "block_and_quarantine" ? "danger" : "primary"}
            busy={resolve.isPending}
            onClick={() =>
              resolve.mutate(
                {
                  id: incident.id,
                  contentHash: incident.contentHash,
                  resolution: chosen.resolution,
                },
                { onSettled: () => setChoice(null) },
              )
            }
          >
            {t(chosen.label)}
          </Button>
          <Button disabled={resolve.isPending} onClick={() => setChoice(null)}>
            {t("common.cancel")}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <ul className="grid gap-2 sm:grid-cols-2">
      {ACTIONS.map(({ resolution, label }) => {
        const reason = unavailableReason(resolution, incident);
        return (
          <li key={resolution}>
            <Button
              className="w-full"
              disabled={reason !== null}
              aria-describedby={reason ? `reason-${resolution}` : undefined}
              onClick={() => setChoice(resolution)}
            >
              {t(label)}
            </Button>
            {reason && (
              <p id={`reason-${resolution}`} className="mt-0.5 text-center text-(length:--font-size-body-sm) text-ink-soft">
                {t(reason)}
              </p>
            )}
          </li>
        );
      })}
    </ul>
  );
}
