import { SafeTextView } from "./SafeTextView";

// 백엔드의 표시 이름에는 한국어 설명이 섞여 있어 다른 언어에서는 제품 이름을 쓴다.
const PRODUCT_NAMES: Record<string, string> = {
  "claude-cli": "Claude Code",
  "codex-cli": "Codex",
  "antigravity-cli": "Antigravity CLI (agy)",
};

export function AnalyzerName({ id, fallback = id }: { id: string; fallback?: string }) {
  if (Object.hasOwn(PRODUCT_NAMES, id)) return PRODUCT_NAMES[id];
  return <SafeTextView text={fallback} />;
}
