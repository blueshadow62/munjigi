import {
  Ban,
  CircleCheck,
  CircleOff,
  Eye,
  Link2,
  RefreshCw,
  ShieldCheck,
  TriangleAlert,
  Unlink,
  type LucideIcon,
} from "lucide-react";
import type { AgentCoverage, AgentSupportLevel, Overview } from "../bindings";
import { IncidentRow } from "../components/IncidentRow";
import { SafeTextView } from "../components/SafeTextView";
import { ScanBar } from "../components/ScanBar";
import { Button, Empty, LoadError, Loading, PageHeader, Section } from "../components/ui";
import { useI18n } from "../lib/i18n";
import {
  useIncidents,
  useInstallHook,
  useOverview,
  usePatchPolicy,
  usePolicy,
  useUninstallHook,
} from "../lib/queries";
import { deriveProtection, type Tone } from "../lib/status";
import { useUi } from "../lib/store";
import { toVisibleString } from "../lib/unicode";

const BANNERS: Record<Tone, { icon: LucideIcon; className: string }> = {
  ok: { icon: ShieldCheck, className: "border-teal bg-[#e3f3f0]" },
  review: { icon: TriangleAlert, className: "border-amber bg-[#fdebc8]" },
  blocked: { icon: Ban, className: "border-block bg-[#fbe3e1]" },
  off: { icon: CircleOff, className: "border-off bg-[#e9ebed]" },
};

function ProtectionBanner() {
  const { t, formatDate, formatRelative } = useI18n();
  const notify = useUi((state) => state.notify);
  const overview = useOverview();
  const policy = usePolicy();
  const patchPolicy = usePatchPolicy();
  const view = deriveProtection(overview.data, overview.isError);
  const { icon: Icon, className } = BANNERS[view.tone];
  const checkedAt = overview.data?.lastHealthCheckAt;
  const paused = !overview.isError && overview.data?.status === "paused";
  const pausedUntil = policy.data?.pausedUntil;

  const check = async () => {
    const result = await overview.refetch();
    if (result.isSuccess) notify({ tone: "info", message: t("home.check_done") });
  };

  return (
    <section
      aria-labelledby="protection-title"
      className={`flex flex-wrap items-center gap-x-5 gap-y-4 rounded-xl border-2 p-5 ${className}`}
    >
      <Icon size={40} strokeWidth={1.8} className="shrink-0" aria-hidden="true" />
      <div className="min-w-64 flex-1">
        <h2 id="protection-title" className="text-xl font-bold">
          {t(view.title)}
        </h2>
        <p>{t(view.description)}</p>
        {view.gaps.length > 0 && (
          <p className="font-semibold">
            {t("status.gaps")}:{" "}
            {view.gaps.map((name, index) => (
              <span key={index}>
                {index > 0 && ", "}
                <SafeTextView text={name} />
              </span>
            ))}
          </p>
        )}
        {paused && pausedUntil && (
          <p className="font-semibold">
            {t("status.paused_until")}: {formatDate(pausedUntil)}
          </p>
        )}
        <p className="mt-1 text-sm">
          {t("home.last_check")}:{" "}
          {checkedAt
            ? `${formatDate(checkedAt)} (${formatRelative(checkedAt)})`
            : t("home.never_checked")}
        </p>
      </div>
      <div className="flex gap-2">
        {paused && (
          <Button
            variant="primary"
            busy={patchPolicy.isPending}
            onClick={() => patchPolicy.mutate({ pausedUntil: null })}
          >
            {t("tray.resume")}
          </Button>
        )}
        <Button busy={overview.isFetching} onClick={() => void check()}>
          {!overview.isFetching && <RefreshCw size={16} aria-hidden="true" />}
          {t("home.check_now")}
        </Button>
      </div>
    </section>
  );
}

function Kpi({
  label,
  value,
  unit,
  description,
}: {
  label: string;
  value: string;
  unit?: string;
  description: string;
}) {
  return (
    <div className="bg-white px-5 py-4">
      <dt className="font-semibold">{label}</dt>
      <dd>
        <span className="text-3xl leading-tight font-bold tabular-nums">{value}</span>
        {unit && <span className="ml-1.5 text-sm text-ink-soft">{unit}</span>}
        <span className="block text-sm text-ink-soft">{description}</span>
      </dd>
    </div>
  );
}

function Kpis({ overview }: { overview: Overview }) {
  const { t, formatNumber } = useI18n();
  return (
    <dl className="grid gap-px overflow-hidden rounded-xl border border-line bg-line sm:grid-cols-3">
      <Kpi
        label={t("home.kpi.pending")}
        value={formatNumber(overview.pendingIncidentsCount)}
        description={t("home.kpi.pending.desc")}
      />
      <Kpi
        label={t("home.kpi.blocked")}
        value={formatNumber(overview.blockedTodayCount)}
        description={t("home.kpi.blocked.desc")}
      />
      <Kpi
        label={t("home.kpi.prompts")}
        value={formatNumber(overview.promptsPer1kCalls)}
        unit={t("home.kpi.prompts.unit")}
        description={t("home.kpi.prompts.desc")}
      />
    </dl>
  );
}

const SUPPORT: Record<AgentSupportLevel, { icon: LucideIcon; className: string }> = {
  block: { icon: ShieldCheck, className: "text-teal-deep" },
  log_only: { icon: Eye, className: "text-amber-deep" },
  unsupported: { icon: CircleOff, className: "text-ink-soft" },
};

function Connection({ agent }: { agent: AgentCoverage }) {
  const { t } = useI18n();
  if (!agent.detected) return <span className="text-ink-soft">{t("coverage.not_detected")}</span>;
  if (agent.hookInstalled) {
    return (
      <span className="inline-flex items-center gap-1.5">
        <CircleCheck size={16} className="text-teal-deep" aria-hidden="true" />
        {t("coverage.connected")}
      </span>
    );
  }
  if (agent.supportLevel !== "block") {
    return <span className="text-ink-soft">{t("coverage.no_hook")}</span>;
  }
  return (
    <span className="inline-flex items-center gap-1.5 font-semibold text-amber-deep">
      <TriangleAlert size={16} aria-hidden="true" />
      {t("coverage.not_connected")}
    </span>
  );
}

function HookToggle({ agent }: { agent: AgentCoverage }) {
  const { t } = useI18n();
  const install = useInstallHook();
  const uninstall = useUninstallHook();
  // 이 PC에 없는 도구에 연결하면 설정 폴더가 새로 생겨 설치된 것으로 잘못 잡힌다.
  if (agent.supportLevel !== "block" || (!agent.detected && !agent.hookInstalled)) return null;
  const action = agent.hookInstalled ? uninstall : install;
  const busy = install.isPending || uninstall.isPending;
  const Icon = agent.hookInstalled ? Unlink : Link2;
  const label = t(agent.hookInstalled ? "coverage.disconnect" : "coverage.connect");
  return (
    <Button
      variant={agent.hookInstalled ? "secondary" : "primary"}
      className="whitespace-nowrap"
      busy={busy}
      aria-label={`${toVisibleString(agent.displayName)}: ${label}`}
      onClick={() => action.mutate(agent.agentId)}
    >
      {!busy && <Icon size={16} aria-hidden="true" />}
      {label}
    </Button>
  );
}

function CoverageTable({ agents }: { agents: AgentCoverage[] }) {
  const { t, formatNumber } = useI18n();
  return (
    <div className="overflow-x-auto rounded-xl border border-line bg-white">
      <table className="w-full min-w-xl text-left">
        <thead className="border-b border-line text-sm text-ink-soft">
          <tr>
            <th scope="col" className="px-5 py-2.5 font-semibold">{t("coverage.agent")}</th>
            <th scope="col" className="px-3 py-2.5 font-semibold">{t("coverage.level")}</th>
            <th scope="col" className="px-3 py-2.5 font-semibold">{t("coverage.connection")}</th>
            <th scope="col" className="px-3 py-2.5 text-right font-semibold">
              {t("coverage.assets")}
            </th>
            <th scope="col" className="px-5 py-2.5 text-right font-semibold">
              {t("coverage.action")}
            </th>
          </tr>
        </thead>
        <tbody className="divide-y divide-line">
          {agents.map((agent) => {
            // 연결되지 않은 도구의 '차단 가능'이 초록으로 보이면 이미 보호 중이라고 오해한다.
            const active = agent.supportLevel !== "block" || agent.hookInstalled;
            const { icon: Icon, className } = SUPPORT[agent.supportLevel];
            return (
              <tr key={agent.agentId}>
                <th scope="row" className="px-5 py-3 font-semibold">
                  <SafeTextView text={agent.displayName} />
                </th>
                <td className="px-3 py-3">
                  <span
                    className={`inline-flex items-center gap-1.5 font-semibold ${active ? className : "text-ink-soft"}`}
                  >
                    <Icon size={16} aria-hidden="true" />
                    {t(`coverage.${agent.supportLevel}`)}
                  </span>
                  <span className="block text-sm text-ink-soft">
                    {t(active ? `coverage.${agent.supportLevel}.desc` : "coverage.block.inactive")}
                  </span>
                </td>
                <td className="px-3 py-3">
                  <Connection agent={agent} />
                </td>
                <td className="px-3 py-3 text-right tabular-nums">
                  {formatNumber(agent.assetCount)}
                </td>
                <td className="px-5 py-3 text-right">
                  <HookToggle agent={agent} />
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

function PendingPreview() {
  const { t } = useI18n();
  const go = useUi((state) => state.go);
  const openIncident = useUi((state) => state.openIncident);
  const incidents = useIncidents();
  const open = incidents.data?.filter((i) => !i.resolved) ?? [];
  return (
    <Section
      title={t("home.pending.title")}
      action={
        open.length > 0 && (
          <Button variant="quiet" onClick={() => go("incidents")}>
            {t("home.pending.all")}
          </Button>
        )
      }
    >
      {incidents.isPending ? (
        <Loading />
      ) : incidents.isError ? (
        <LoadError error={incidents.error} onRetry={() => void incidents.refetch()} />
      ) : open.length === 0 ? (
        <Empty title={t("incidents.empty")} body={t("incidents.empty_body")} />
      ) : (
        <ul className="divide-y divide-line overflow-hidden rounded-xl border border-line bg-white">
          {open.slice(0, 3).map((incident) => (
            <li key={incident.id}>
              <IncidentRow incident={incident} onSelect={() => openIncident(incident.id)} />
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

export function Home() {
  const { t } = useI18n();
  const overview = useOverview();
  return (
    <>
      <PageHeader title={t("nav.home")} />
      <div className="space-y-7">
        {overview.isPending ? (
          <Loading />
        ) : (
          <>
            <ProtectionBanner />
            <ScanBar />
            {overview.isError ? (
              // 실패한 뒤의 옛 수치는 지금 상태로 오해되므로 보여 주지 않는다.
              <LoadError error={overview.error} onRetry={() => void overview.refetch()} />
            ) : (
              <>
                <Kpis overview={overview.data} />
                <PendingPreview />
                <Section
                  title={t("home.coverage.title")}
                  description={t("home.coverage.desc")}
                >
                  <CoverageTable agents={overview.data.agents} />
                </Section>
              </>
            )}
          </>
        )}
      </div>
    </>
  );
}
