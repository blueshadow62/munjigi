import { create } from "zustand";
import type { AiAnalyzerInfo, AssetDetail } from "../bindings";
import { toVisibleString } from "./unicode";

const STORAGE_KEY = "munjigi.analyzer";

function readStored(): string | null {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

interface AnalyzerState {
  preferredId: string | null;
  setPreferred: (id: string) => void;
}

// 정책 파일(PolicySnapshot)에 분석기 항목이 없어 이 화면의 저장소에 둔다.
export const useAnalyzerStore = create<AnalyzerState>((set) => ({
  preferredId: readStored(),
  setPreferred: (preferredId) => {
    try {
      localStorage.setItem(STORAGE_KEY, preferredId);
    } catch {
      // 저장소를 못 쓰는 환경에서도 이번 실행의 선택은 유지한다.
    }
    set({ preferredId });
  },
}));

/** 고른 분석기가 사라졌을 때 다른 회사의 AI로 몰래 바꿔 보내지 않도록 undefined를 돌려준다. */
export function pickAnalyzer(analyzers: AiAnalyzerInfo[], preferredId: string | null) {
  return analyzers.find((a) => a.available && (preferredId === null || a.id === preferredId));
}

const oneLine = (text: string) => JSON.stringify(toVisibleString(text));
const LEVEL_ORDER = { blocked: 0, needs_review: 1, info: 2 };

/**
 * AI에 보낼 요약. 파일 원문 대신 검사 결과와 짧은 발췌를 담는다.
 * 백엔드가 4,000자에서 자르므로 중요한 근거를 앞에 둔다.
 */
export function buildAnalysisSummary({
  summary,
  sourceLabel,
  capabilities,
  findings,
  parseWarnings,
}: AssetDetail): string {
  // PC 폴더 경로에는 사용자 이름이 들어 있을 수 있어 공개 주소일 때에 한해 보낸다.
  const source = sourceLabel.startsWith("https://") ? oneLine(sourceLabel) : "local folder";
  const sorted = [...findings].sort(
    (a, b) => LEVEL_ORDER[a.actionLevel] - LEVEL_ORDER[b.actionLevel],
  );
  return [
    `kind: ${summary.kind}`,
    `source: ${source}`,
    `static_result: ${summary.actionLevel}`,
    `capabilities: ${capabilities.slice(0, 12).map((c) => `${c.kind}(${oneLine(c.scope.slice(0, 80))})`).join(", ") || "none"}`,
    `findings: ${summary.findingsCount}`,
    ...sorted.map(
      (f) =>
        `- ${f.ruleId} ${f.severity}/${f.confidence} at ${oneLine(f.relativePath ?? "n/a")}:${f.line ?? "-"} excerpt=${oneLine(f.excerpt.slice(0, 300))}`,
    ),
    `scan_notes: ${parseWarnings.slice(0, 10).map(oneLine).join(", ") || "none"}`,
  ].join("\n");
}

/** 이름은 백엔드 프롬프트에 그대로 들어가므로 줄바꿈과 백틱을 없앤다. */
export const promptSafeName = (name: string) =>
  toVisibleString(name).replace(/[`\r\n\t]/g, " ").slice(0, 120);
