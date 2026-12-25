import { Blocks, House, ListChecks, SlidersHorizontal, type LucideIcon } from "lucide-react";
import { useI18n } from "../lib/i18n";
import { useIncidents, useOverview } from "../lib/queries";
import { deriveProtection, deriveSymbol } from "../lib/status";
import { useUi, type View } from "../lib/store";
import { GatGate } from "./GatGate";
import { LanguageSelect } from "./LanguageSelect";

const NAV: ReadonlyArray<{ view: View; icon: LucideIcon }> = [
  { view: "home", icon: House },
  { view: "assets", icon: Blocks },
  { view: "incidents", icon: ListChecks },
  { view: "logs", icon: SlidersHorizontal },
];

export function Sidebar() {
  const { t, formatNumber } = useI18n();
  const view = useUi((state) => state.view);
  const go = useUi((state) => state.go);
  const overview = useOverview();
  const incidents = useIncidents();

  const protection = deriveProtection(overview.data, overview.isError);
  const tone = deriveSymbol(protection, incidents.isError ? undefined : incidents.data);
  // 미처리 사건 때문이 아니라 보호 자체에 문제가 있으면 그 이유를 이름으로 보여 준다.
  const label =
    tone === protection.tone && tone !== "ok" ? t(protection.title) : t(`symbol.${tone}`);
  const open = incidents.data?.filter((i) => !i.resolved).length ?? 0;

  return (
    <aside className="on-ink flex w-60 shrink-0 flex-col bg-ink text-white max-md:w-full">
      <div className="flex items-center gap-3 px-4 pt-5 pb-4 max-md:py-3">
        <div className="grid size-14 shrink-0 place-items-center rounded-xl bg-hanji">
          <GatGate tone={tone} className="h-11" />
        </div>
        <div className="min-w-0">
          <p className="text-xl leading-tight font-bold">{t("app.name")}</p>
          <p role="status" className="text-sm leading-snug text-hanji">
            {overview.isPending ? t("common.loading") : label}
          </p>
        </div>
      </div>
      <nav aria-label={t("nav.label")} className="px-2.5 max-md:pb-2">
        <ul className="space-y-0.5 max-md:flex max-md:flex-wrap max-md:gap-1 max-md:space-y-0">
          {NAV.map(({ view: target, icon: Icon }) => (
            <li key={target}>
              <button
                type="button"
                onClick={() => go(target)}
                aria-current={view === target ? "page" : undefined}
                className="flex w-full items-center gap-2.5 rounded-md px-3 py-2 text-left font-medium hover:bg-white/10 aria-[current=page]:bg-hanji aria-[current=page]:text-ink"
              >
                <Icon size={18} className="shrink-0" aria-hidden="true" />
                <span className="flex-1">{t(`nav.${target}`)}</span>
                {target === "incidents" && open > 0 && (
                  <span className="rounded bg-amber px-1.5 text-sm font-bold text-ink">
                    {formatNumber(open)}
                  </span>
                )}
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <div className="mt-auto space-y-3 px-5 py-4 max-md:hidden">
        <LanguageSelect className="w-full rounded-md border border-white/40 bg-ink px-2.5 py-1.5 text-sm text-white" />
        <p className="text-[13px] leading-snug text-white/70">{t("app.tagline")}</p>
      </div>
    </aside>
  );
}
