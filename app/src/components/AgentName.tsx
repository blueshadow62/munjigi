import { useI18n } from "../lib/i18n";
import { SafeTextView } from "./SafeTextView";

const PRODUCT_NAMES: Record<string, string> = {
  "claude-code": "Claude Code",
  "claude-desktop": "Claude Desktop",
  codex: "Codex",
  cursor: "Cursor",
  "antigravity-cli": "Antigravity CLI (agy)",
};

export function AgentName({ id }: { id: string }) {
  const { t } = useI18n();
  if (id === "shared-agents") return t("agent.shared");
  if (id === "manual-scan") return t("agent.manual");
  if (id === "github-precheck") return t("agent.precheck.github");
  if (id === "npm-precheck") return t("agent.precheck.npm");
  if (id === "pypi-precheck") return t("agent.precheck.pypi");
  if (Object.hasOwn(PRODUCT_NAMES, id)) return PRODUCT_NAMES[id];
  return <SafeTextView text={id} />;
}
