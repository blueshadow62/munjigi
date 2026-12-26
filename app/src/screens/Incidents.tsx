import { useState } from "react";
import type { IncidentDetail } from "../bindings";
import { FindingLocation } from "../components/FindingCard";
import { isRealHash } from "../components/HashPanel";
import { IncidentRow } from "../components/IncidentRow";
import { MasterDetail } from "../components/MasterDetail";
import { RuleText } from "../components/Message";
import { ResolveActions } from "../components/ResolveActions";
import { SafeTextView } from "../components/SafeTextView";
import { SemanticDiff } from "../components/SemanticDiff";
import { Empty, LevelBadge, LoadError, Loading, PageHeader, Segmented } from "../components/ui";
import { useI18n } from "../lib/i18n";
import { useIncident, useIncidents } from "../lib/queries";
import { useUi } from "../lib/store";

function EvidenceSummary({ incident }: { incident: IncidentDetail }) {
  const { t } = useI18n();
  const { summary, findings } = incident;
  const main = findings[0];
  return (
    <section>
      <h3 className="mb-2 text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("incident.summary")}</h3>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5">
        <dt className="text-ink-soft">{t("incident.what")}</dt>
        <dd>
          <RuleText ruleId={summary.titleRuleId} part="body" params={summary.params} />
        </dd>
        <dt className="text-ink-soft">{t("incident.where")}</dt>
        <dd>{main ? <FindingLocation finding={main} /> : t("incident.no_path")}</dd>
        <dt className="text-ink-soft">{t("incident.certainty")}</dt>
        <dd>
          {main
            ? `${t(`confidence.${main.confidence}`)} · ${t(`lane.${main.lane}`)}`
            : t("common.unknown")}
        </dd>
      </dl>
    </section>
  );
}

function IncidentPane({ id }: { id: string }) {
  const { t, formatDate } = useI18n();
  const query = useIncident(id);
  if (query.isPending) return <Loading />;
  if (query.isError) return <LoadError error={query.error} onRetry={() => void query.refetch()} />;
  const incident = query.data;
  const { summary, findings } = incident;
  return (
    <div className="space-y-(--section-gap)">
      <header>
        <div className="flex items-start justify-between gap-3">
          <h2 className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
            <RuleText ruleId={summary.titleRuleId} part="title" params={summary.params} />
          </h2>
          <LevelBadge level={summary.actionLevel} />
        </div>
        <p className="text-(length:--font-size-body-sm) text-ink-soft">
          {t(`incident.kind.${summary.kind}`)} · {formatDate(summary.createdAt)} ·{" "}
          <SafeTextView text={summary.titleRuleId} className="font-mono" />
        </p>
      </header>

      <EvidenceSummary incident={incident} />
      <SemanticDiff incident={incident} />

      {findings.length > 0 && (
        <section>
          <h3 className="mb-2 text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("excerpt.title")}</h3>
          <div className="space-y-3">
            {findings.map((finding) => (
              <SafeTextView
                key={finding.id}
                text={finding.excerpt}
                variant="block"
                truncated={finding.excerptTruncated}
              />
            ))}
          </div>
        </section>
      )}

      {isRealHash(summary.contentHash) && (
        <section>
          <h3 className="mb-2 text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("hash.title")}</h3>
          <p className="font-mono text-(length:--font-size-body-sm) break-all">{summary.contentHash}</p>
        </section>
      )}

      <section className="border-t border-line pt-4">
        <h3 className="mb-3 text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("resolve.title")}</h3>
        <ResolveActions incident={summary} />
      </section>
    </div>
  );
}

export function Incidents() {
  const { t, formatNumber } = useI18n();
  const incidents = useIncidents();
  const pickedId = useUi((state) => state.incidentId);
  const openIncident = useUi((state) => state.openIncident);
  const all = incidents.data ?? [];
  const pickedItem = all.find((i) => i.id === pickedId);
  const [tab, setTab] = useState<"open" | "resolved">(pickedItem?.resolved ? "resolved" : "open");
  const count = (resolved: boolean) => all.filter((i) => i.resolved === resolved).length;
  const visible = all.filter((i) => i.resolved === (tab === "resolved"));
  const shownId = pickedItem?.id ?? visible[0]?.id;

  return (
    <>
      <PageHeader title={t("nav.incidents")} description={t("incidents.desc")} />
      {incidents.isPending ? (
        <Loading />
      ) : incidents.isError ? (
        <LoadError error={incidents.error} onRetry={() => void incidents.refetch()} />
      ) : all.length === 0 ? (
        <Empty title={t("incidents.empty")} body={t("incidents.empty_body")} />
      ) : (
        <MasterDetail
          picked={pickedItem !== undefined}
          onBack={() => openIncident(null)}
          list={
            <>
              <div className="mb-3">
                <Segmented
                  label={t("assets.filter_level")}
                  value={tab}
                  onChange={(next) => {
                    setTab(next);
                    openIncident(null);
                  }}
                  options={[
                    { value: "open", label: `${t("incidents.open")} ${formatNumber(count(false))}` },
                    {
                      value: "resolved",
                      label: `${t("incidents.resolved")} ${formatNumber(count(true))}`,
                    },
                  ]}
                />
              </div>
              {visible.length === 0 ? (
                <Empty
                  title={t(tab === "open" ? "incidents.empty" : "incidents.empty_resolved")}
                />
              ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
                  {visible.map((incident) => (
                    <li key={incident.id}>
                      <IncidentRow
                        incident={incident}
                        selected={incident.id === shownId}
                        onSelect={() => openIncident(incident.id)}
                      />
                    </li>
                  ))}
                </ul>
              )}
            </>
          }
          detail={
            shownId ? (
              <IncidentPane key={shownId} id={shownId} />
            ) : (
              <p className="text-ink-soft">{t("incidents.select")}</p>
            )
          }
        />
      )}
    </>
  );
}
