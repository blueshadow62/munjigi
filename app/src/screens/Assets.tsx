import { ScanSearch } from "lucide-react";
import { useState } from "react";
import type { ActionLevel, AssetDetail, AssetKind, AssetSummary } from "../bindings";
import { AgentName } from "../components/AgentName";
import { ApprovalPanel } from "../components/ApprovalPanel";
import { AssetActions } from "../components/AssetActions";
import { AssetDetailView } from "../components/AssetDetailView";
import { MasterDetail } from "../components/MasterDetail";
import { QuarantineList } from "../components/QuarantineList";
import { SafeTextView } from "../components/SafeTextView";
import { ScanDialog } from "../components/ScanDialog";
import {
  Button,
  CAPABILITY_ICONS,
  Empty,
  LevelBadge,
  LoadError,
  Loading,
  PageHeader,
  Segmented,
} from "../components/ui";
import { useI18n } from "../lib/i18n";
import { useAsset, useAssets, useIncidents, useQuarantined } from "../lib/queries";
import { useUi } from "../lib/store";

const KINDS: ReadonlyArray<AssetKind | "all"> = ["all", "skill", "mcp_server", "hook", "plugin"];
const LEVELS: ReadonlyArray<ActionLevel | "all"> = ["all", "blocked", "needs_review", "info"];
const LEVEL_ORDER: Record<ActionLevel, number> = { blocked: 0, needs_review: 1, info: 2 };

function AssetRow({
  asset,
  selected,
  onSelect,
}: {
  asset: AssetSummary;
  selected: boolean;
  onSelect: () => void;
}) {
  const { t, formatNumber } = useI18n();
  return (
    <button
      type="button"
      onClick={onSelect}
      aria-current={selected || undefined}
      className="flex w-full items-start justify-between gap-3 px-(--card-padding) py-3 text-left -outline-offset-2 hover:bg-(--color-bg-hover) aria-[current=true]:bg-hanji"
    >
      <span className="min-w-0">
        <span className="block font-semibold">
          <SafeTextView text={asset.name} />
        </span>
        <span className="block text-(length:--font-size-body-sm) text-ink-soft">
          {t(`kind.${asset.kind}`)} · <AgentName id={asset.hostAgent} />
          {asset.findingsCount > 0 && (
            <> · {t("assets.findings_count", { n: formatNumber(asset.findingsCount) })}</>
          )}
        </span>
        <span className="mt-1.5 flex gap-2 text-ink-soft">
          {[...new Set(asset.capabilities)].map((kind) => {
            const Icon = CAPABILITY_ICONS[kind];
            return (
              <span key={kind} title={t(`capability.${kind}`)}>
                <Icon size={15} aria-hidden="true" />
                <span className="sr-only">{t(`capability.${kind}`)}</span>
              </span>
            );
          })}
        </span>
      </span>
      <LevelBadge level={asset.actionLevel} />
    </button>
  );
}

/**
 * 백엔드의 `get_asset`은 approvedHash를 채우지 않고 승인 뒤의 변경도 상태에 반영하지 않는다.
 * `list_assets`가 준 값을 합쳐 목록과 상세가 같은 상태를 보이게 한다.
 */
function withApproval(detail: AssetDetail, listedHash: string | null): AssetDetail {
  const { summary } = detail;
  const approvedHash = summary.approvedHash ?? listedHash;
  const changed = approvedHash !== null && approvedHash !== summary.contentHash;
  const actionLevel =
    changed && summary.actionLevel === "info" ? "needs_review" : summary.actionLevel;
  return { ...detail, summary: { ...summary, approvedHash, actionLevel } };
}

function AssetPane({ id, approvedHash }: { id: string; approvedHash: string | null }) {
  const { t } = useI18n();
  const asset = useAsset(id);
  const incidents = useIncidents();
  const openIncident = useUi((state) => state.openIncident);
  if (asset.isPending) return <Loading />;
  if (asset.isError) return <LoadError error={asset.error} onRetry={() => void asset.refetch()} />;
  const detail = withApproval(asset.data, approvedHash);
  const related = incidents.data?.find((i) => i.assetId === id && !i.resolved);
  return (
    <>
      {related && (
        <div className="mb-(--section-gap)">
          <Button variant="primary" onClick={() => openIncident(related.id)}>
            {t("detail.open_incident")}
          </Button>
        </div>
      )}
      <AssetDetailView detail={detail} approval={<ApprovalPanel summary={detail.summary} />} />
      <AssetActions detail={detail} />
    </>
  );
}

export function Assets() {
  const { t, formatNumber } = useI18n();
  const assets = useAssets();
  const quarantined = useQuarantined();
  const [tab, setTab] = useState<"installed" | "quarantine">("installed");
  const pickedId = useUi((state) => state.assetId);
  const openAsset = useUi((state) => state.openAsset);
  const [kind, setKind] = useState<AssetKind | "all">("all");
  const [level, setLevel] = useState<ActionLevel | "all">("all");
  const [search, setSearch] = useState("");
  const [scanning, setScanning] = useState(false);

  const withCount = (label: string, items: unknown[] | undefined) =>
    items ? `${label} (${formatNumber(items.length)})` : label;
  const reset = () => {
    setKind("all");
    setLevel("all");
    setSearch("");
  };
  const needle = search.trim().toLowerCase();
  const all = assets.data ?? [];
  const visible = all
    .filter(
      (a) =>
        (kind === "all" || a.kind === kind) &&
        (level === "all" || a.actionLevel === level) &&
        a.name.toLowerCase().includes(needle),
    )
    .sort((a, b) => LEVEL_ORDER[a.actionLevel] - LEVEL_ORDER[b.actionLevel]);
  const picked = all.some((a) => a.id === pickedId) ? pickedId : null;
  const shownId = picked ?? visible[0]?.id;
  const shown = all.find((a) => a.id === shownId);

  return (
    <>
      <PageHeader
        title={t("nav.assets")}
        description={t("assets.desc")}
        action={
          <Button variant="primary" onClick={() => setScanning(true)}>
            <ScanSearch size={17} aria-hidden="true" />
            {t("scan.open")}
          </Button>
        }
      />
      {scanning && <ScanDialog onClose={() => setScanning(false)} />}
      <div className="mb-(--section-gap)">
        <Segmented
          label={t("assets.tabs")}
          value={tab}
          onChange={setTab}
          options={[
            { value: "installed", label: withCount(t("assets.tab.installed"), assets.data) },
            { value: "quarantine", label: withCount(t("assets.tab.quarantine"), quarantined.data) },
          ]}
        />
      </div>
      {tab === "quarantine" ? (
        <QuarantineList />
      ) : assets.isPending ? (
        <Loading />
      ) : assets.isError ? (
        <LoadError error={assets.error} onRetry={() => void assets.refetch()} />
      ) : all.length === 0 ? (
        <Empty title={t("assets.empty")} body={t("assets.empty_body")} />
      ) : (
        <MasterDetail
          picked={picked !== null}
          onBack={() => openAsset(null)}
          list={
            <>
              <div className="mb-3 space-y-2">
                <input
                  type="search"
                  className="field py-1"
                  placeholder={t("assets.search")}
                  aria-label={t("assets.search")}
                  value={search}
                  onChange={(event) => setSearch(event.target.value)}
                />
                <Segmented
                  label={t("assets.filter_kind")}
                  value={kind}
                  onChange={setKind}
                  options={KINDS.map((value) => ({ value, label: t(`kind.${value}`) }))}
                />
                <Segmented
                  label={t("assets.filter_level")}
                  value={level}
                  onChange={setLevel}
                  options={LEVELS.map((value) => ({
                    value,
                    label: value === "all" ? t("kind.all") : t(`action.${value}`),
                  }))}
                />
                <p role="status" className="text-(length:--font-size-body-sm) text-ink-soft">
                  {t("assets.count", {
                    shown: formatNumber(visible.length),
                    total: formatNumber(all.length),
                  })}
                </p>
              </div>
              {visible.length === 0 ? (
                <Empty
                  title={t("assets.no_match")}
                  action={<Button onClick={reset}>{t("assets.reset")}</Button>}
                />
              ) : (
                <ul className="divide-y divide-line overflow-hidden rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
                  {visible.map((asset) => (
                    <li key={asset.id}>
                      <AssetRow
                        asset={asset}
                        selected={asset.id === shownId}
                        onSelect={() => openAsset(asset.id)}
                      />
                    </li>
                  ))}
                </ul>
              )}
            </>
          }
          detail={
            shown ? (
              <AssetPane key={shown.id} id={shown.id} approvedHash={shown.approvedHash} />
            ) : (
              <p className="text-ink-soft">{t("assets.select")}</p>
            )
          }
        />
      )}
    </>
  );
}
