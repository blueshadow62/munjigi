import { AnalyzerPanel } from "../components/AnalyzerPanel";
import { RuleText } from "../components/Message";
import { EngineInfo, SecretsPanel } from "../components/SecretsPanel";
import { PcPostureCard, SettingsPanel } from "../components/SettingsPanel";
import { TestLab } from "../components/TestLab";
import { Empty, LevelBadge, LoadError, Loading, PageHeader, Section } from "../components/ui";
import { useI18n } from "../lib/i18n";
import { useIncidents } from "../lib/queries";
import { useUi } from "../lib/store";

function History() {
  const { t, formatDate } = useI18n();
  const incidents = useIncidents();
  const openIncident = useUi((state) => state.openIncident);
  if (incidents.isPending) return <Loading />;
  if (incidents.isError) {
    return <LoadError error={incidents.error} onRetry={() => void incidents.refetch()} />;
  }
  if (incidents.data.length === 0) return <Empty title={t("history.empty")} />;
  const rows = [...incidents.data].sort(
    (a, b) => Date.parse(b.createdAt) - Date.parse(a.createdAt),
  );
  return (
    <div className="ds-table-scroll max-h-96 overflow-y-auto rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
      <table className="w-full min-w-xl text-left">
        <thead className="sticky top-0 bg-(--color-bg-subtle) text-(length:--font-size-body-sm) text-ink-soft shadow-[0_1px_0_var(--color-line)]">
          <tr>
            <th scope="col" className="px-(--card-padding) py-2 font-semibold">{t("history.time")}</th>
            <th scope="col" className="px-3 py-2 font-semibold">{t("history.event")}</th>
            <th scope="col" className="px-3 py-2 font-semibold">{t("history.level")}</th>
            <th scope="col" className="px-(--card-padding) py-2 font-semibold">{t("history.state")}</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-line">
          {rows.map((incident) => (
            <tr key={incident.id} className="hover:bg-(--color-bg-hover)">
              <td className="px-(--card-padding) py-2 text-(length:--font-size-body-sm) whitespace-nowrap ds-tabular">
                {formatDate(incident.createdAt)}
              </td>
              <td className="px-3 py-2">
                <button
                  type="button"
                  className="min-h-(--control-height-default) text-left font-medium underline-offset-4 hover:underline"
                  onClick={() => openIncident(incident.id)}
                >
                  <RuleText ruleId={incident.titleRuleId} part="title" params={incident.params} />
                </button>
              </td>
              <td className="px-3 py-2">
                <LevelBadge level={incident.actionLevel} />
              </td>
              <td className="px-(--card-padding) py-2 whitespace-nowrap">
                {t(incident.resolved ? "incidents.resolved" : "incidents.open")}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function Logs() {
  const { t } = useI18n();
  return (
    <>
      <PageHeader title={t("nav.logs")} description={t("logs.desc")} />
      <div className="space-y-(--section-gap)">
        <TestLab />
        <Section title={t("history.title")}>
          <History />
        </Section>
        <div className="grid items-start gap-(--section-gap) @3xl:grid-cols-2">
          <SettingsPanel />
          <PcPostureCard />
        </div>
        <SecretsPanel />
        <AnalyzerPanel />
        <EngineInfo />
      </div>
    </>
  );
}
