import { TriangleAlert } from "lucide-react";
import { Fragment, type ReactNode } from "react";
import type { AssetDetail, CapabilityKind } from "../bindings";
import { isMessageKey, useI18n } from "../lib/i18n";
import { AgentName } from "./AgentName";
import { FindingCard } from "./FindingCard";
import { HashPanel } from "./HashPanel";
import { SafeTextView } from "./SafeTextView";
import { CAPABILITY_ICONS, LevelBadge } from "./ui";

function groupScopes({ summary, capabilities }: AssetDetail) {
  // 상세 응답에 빠진 권한이 있으면 요약의 권한으로 채워 '권한 없음'으로 보이지 않게 한다.
  const scopes = new Map<CapabilityKind, Set<string>>(
    summary.capabilities.map((kind) => [kind, new Set<string>()]),
  );
  for (const { kind, scope } of capabilities) {
    const set = scopes.get(kind) ?? new Set<string>();
    set.add(scope);
    scopes.set(kind, set);
  }
  return [...scopes].map(([kind, set]) => ({ kind, scopes: [...set] }));
}

const SCOPE_PREFIX = "scope_note: ";
const REPOSITORY_PREFIX = "repository: ";

/** 백엔드는 검사 범위와 저장소 주소도 parseWarnings에 담아 보낸다. 실제 경고와 나눈다. */
function splitNotes(parseWarnings: string[]) {
  const pick = (prefix: string) =>
    parseWarnings.filter((w) => w.startsWith(prefix)).map((w) => w.slice(prefix.length));
  return {
    scopes: pick(SCOPE_PREFIX),
    repositories: pick(REPOSITORY_PREFIX),
    warnings: parseWarnings.filter(
      (w) => !w.startsWith(SCOPE_PREFIX) && !w.startsWith(REPOSITORY_PREFIX),
    ),
  };
}

const PRECHECK_AGENTS = ["manual-scan", "github-precheck", "npm-precheck", "pypi-precheck"];

function ScopeNote({ code }: { code: string }) {
  const { t } = useI18n();
  const key = `scope.${code}`;
  return isMessageKey(key) ? t(key) : <SafeTextView text={code} />;
}

/** 콜론 뒤가 파일 이름이 아니라 고정 코드인 경고. 번역문에 뜻이 들어 있어 코드는 숨긴다. */
const FIXED_DETAILS = ["max_file_count_reached", "zip_may_differ_from_clone"];

function ParseWarning({ warning }: { warning: string }) {
  const { t } = useI18n();
  const split = warning.indexOf(": ");
  const key = `warning.${split < 0 ? warning : warning.slice(0, split)}`;
  if (!isMessageKey(key)) return <SafeTextView text={warning} />;
  return (
    <>
      {t(key)}
      {split >= 0 && !FIXED_DETAILS.includes(warning.slice(split + 2)) && (
        <>
          {": "}
          <SafeTextView text={warning.slice(split + 2)} className="font-mono text-(length:--font-size-body-sm)" />
        </>
      )}
    </>
  );
}

export function AssetDetailView({
  detail,
  approval,
}: {
  detail: AssetDetail;
  /** 설치된 항목의 승인 상태. 설치 전 검사 결과에는 승인할 대상이 없어 넘기지 않는다. */
  approval?: ReactNode;
}) {
  const { t, formatDate, formatNumber } = useI18n();
  const { summary, findings } = detail;
  const { scopes, repositories, warnings } = splitNotes(detail.parseWarnings);
  const isPrecheck = PRECHECK_AGENTS.includes(summary.hostAgent);
  const isPackage = summary.hostAgent === "npm-precheck" || summary.hostAgent === "pypi-precheck";
  const capabilities = groupScopes(detail);
  const missing = summary.findingsCount - findings.length;

  return (
    <div className="space-y-(--section-gap)">
      <header>
        <div className="flex items-start justify-between gap-3">
          <h2 className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">
            <SafeTextView text={summary.name} />
          </h2>
          <LevelBadge level={summary.actionLevel} />
        </div>
        <dl className="mt-2 grid grid-cols-[auto_1fr] gap-x-4 gap-y-0.5 text-(length:--font-size-body-sm)">
          <dt className="text-ink-soft">{t("assets.filter_kind")}</dt>
          <dd>{t(`kind.${summary.kind}`)}</dd>
          <dt className="text-ink-soft">{t("detail.agent")}</dt>
          <dd>
            <AgentName id={summary.hostAgent} />
          </dd>
          <dt className="text-ink-soft">{t("detail.source")}</dt>
          <dd>
            <SafeTextView text={detail.sourceLabel} />
          </dd>
          {repositories.map((url) => (
            <Fragment key={url}>
              <dt className="text-ink-soft">{t("detail.repository")}</dt>
              <dd>
                <SafeTextView text={url} />
              </dd>
            </Fragment>
          ))}
          <dt className="text-ink-soft">{t("detail.updated")}</dt>
          <dd>{formatDate(summary.updatedAt)}</dd>
        </dl>
      </header>

      {approval}

      <section>
        <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("detail.capabilities")}</h3>
        <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("detail.capabilities.desc")}</p>
        {capabilities.length === 0 ? (
          <p className="mt-2">{t("detail.capabilities.none")}</p>
        ) : (
          <ul className="mt-3 divide-y divide-line rounded-(--radius-card) border border-line bg-(--color-bg-surface)">
            {capabilities.map(({ kind, scopes }) => {
              const Icon = CAPABILITY_ICONS[kind];
              return (
                <li key={kind} className="flex gap-3 px-(--card-padding) py-2">
                  <Icon size={18} className="mt-0.5 shrink-0" aria-hidden="true" />
                  <div className="min-w-0">
                    <p className="font-semibold">{t(`capability.${kind}`)}</p>
                    <p className="text-(length:--font-size-body-sm) text-ink-soft">
                      {scopes.length === 0
                        ? t("detail.capabilities.no_scope")
                        : scopes.map((scope, index) => (
                            <span key={scope}>
                              {index > 0 && ", "}
                              <SafeTextView text={scope} className="font-mono text-(length:--font-size-body-sm)" />
                            </span>
                          ))}
                    </p>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      <section>
        <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("detail.findings")}</h3>
        <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("detail.findings.desc")}</p>
        <div className="mt-3 space-y-3">
          {missing > 0 && (
            <p className="flex gap-2 rounded-(--radius-card) border border-amber bg-hanji px-(--card-padding) py-3">
              <TriangleAlert size={18} className="mt-0.5 shrink-0" aria-hidden="true" />
              {t("detail.findings.missing", { n: formatNumber(missing) })}
            </p>
          )}
          {findings.map((finding) => (
            <FindingCard key={finding.id} finding={finding} />
          ))}
          {summary.findingsCount === 0 && findings.length === 0 && (
            <p>{t("detail.findings.none")}</p>
          )}
        </div>
      </section>

      {warnings.length > 0 && (
        <section>
          <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("detail.warnings")}</h3>
          <ul className="mt-1.5 list-disc space-y-0.5 pl-5">
            {warnings.map((warning, index) => (
              <li key={index}>
                <ParseWarning warning={warning} />
              </li>
            ))}
          </ul>
        </section>
      )}

      <section>
        <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t(isPackage ? "hash.package.title" : "hash.title")}</h3>
        <p className="mb-2 text-(length:--font-size-body-sm) text-ink-soft">
          {t(isPackage ? "hash.package.desc" : "hash.desc")}
        </p>
        <HashPanel current={summary.contentHash} approved={summary.approvedHash} />
      </section>

      {(isPrecheck || scopes.length > 0) && (
        <section className="rounded-(--radius-card) border border-amber bg-hanji px-(--card-padding) py-3">
          <h3 className="text-(length:--font-size-h3) leading-(--line-height-h3) font-bold">{t("detail.scope")}</h3>
          <ul className="mt-1 list-disc space-y-0.5 pl-5">
            {scopes.map((code) => (
              <li key={code}>
                <ScopeNote code={code} />
              </li>
            ))}
            <li>{t("scope.static")}</li>
          </ul>
        </section>
      )}
    </div>
  );
}
