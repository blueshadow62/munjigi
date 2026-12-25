import type { IncidentSummary, Overview } from "../bindings";
import type { MessageKey } from "./i18n";

export type Tone = "ok" | "review" | "blocked" | "off";

export interface ProtectionView {
  tone: Tone;
  title: MessageKey;
  description: MessageKey;
  /** 설치되어 있고 차단을 지원하지만 연결되지 않은 AI 도구 */
  gaps: string[];
}

const STALE_AFTER_MS = 24 * 60 * 60 * 1000;

/**
 * 초록색(ok)은 '보호 중 + 최근 점검 성공 + 연결 빠짐 없음'을 모두 확인했을 때에 한해 돌려준다.
 * 모르거나 실패한 상태는 전부 다른 색으로 떨어진다.
 */
export function deriveProtection(overview: Overview | undefined, failed: boolean): ProtectionView {
  if (failed || !overview) {
    return { tone: "review", title: "status.unknown", description: "status.unknown.desc", gaps: [] };
  }
  const gaps = overview.agents
    .filter((a) => a.detected && a.supportLevel === "block" && !a.hookInstalled)
    .map((a) => a.displayName);

  switch (overview.status) {
    case "disabled":
      return { tone: "off", title: "status.disabled", description: "status.disabled.desc", gaps };
    case "paused":
      return { tone: "off", title: "status.paused", description: "status.paused.desc", gaps };
    case "degraded":
      return { tone: "review", title: "status.degraded", description: "status.degraded.desc", gaps };
    case "protected": {
      if (gaps.length > 0) {
        return { tone: "review", title: "status.degraded", description: "status.degraded.desc", gaps };
      }
      const checkedAt = Date.parse(overview.lastHealthCheckAt ?? "");
      if (Number.isNaN(checkedAt) || Date.now() - checkedAt > STALE_AFTER_MS) {
        return {
          tone: "review",
          title: "status.unverified",
          description: "status.unverified.desc",
          gaps,
        };
      }
      return { tone: "ok", title: "status.protected", description: "status.protected.desc", gaps };
    }
    default:
      // 백엔드가 새 상태 값을 보내도 초록색으로 보이지 않게 한다.
      return { tone: "review", title: "status.unknown", description: "status.unknown.desc", gaps };
  }
}

/** 사이드바 심볼: 보호가 꺼졌으면 그 사실이 먼저고, 다음으로 미처리 사건을 반영한다. */
export function deriveSymbol(
  protection: ProtectionView,
  incidents: IncidentSummary[] | undefined,
): Tone {
  if (protection.tone === "off") return "off";
  const open = incidents?.filter((i) => !i.resolved) ?? [];
  if (open.some((i) => i.actionLevel === "blocked")) return "blocked";
  if (protection.tone === "review" || open.length > 0) return "review";
  return incidents ? protection.tone : "review";
}
