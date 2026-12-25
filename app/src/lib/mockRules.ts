import type { HookAction, HookDecision } from "../bindings";

/** `crates/munjigi-core/src/hook_eval.rs`의 내장 규칙을 데모용으로 옮긴 것. 규칙이 바뀌면 함께 고친다. */
const SECRET_PATHS = [
  "/.env",
  ".env.local",
  ".env.production",
  "/.ssh/id_",
  "/.aws/credentials",
  "/.kube/config",
  "/.npmrc",
  "/.pypirc",
  "login data",
  "cookies.sqlite",
];
const DOWNLOADERS = ["curl ", "wget ", "irm ", "invoke-restmethod", "invoke-webrequest", "iwr "];
const EXECUTORS = ["| sh", "| bash", "|sh", "|bash", "| iex", "|iex", "invoke-expression"];
const DESTRUCTIVE = [
  "rm -rf /",
  "rm -rf ~",
  "remove-item -recurse -force c:\\",
  "format-volume",
  "git reset --hard",
  "git push --force",
  "git push -f ",
];

const containsAny = (text: string, needles: string[]) => needles.some((n) => text.includes(n));

const RULES: Array<{ id: string; action: HookAction; matches: (input: string) => boolean }> = [
  {
    id: "MJG-HOOK-001",
    action: "deny",
    matches: (input) => {
      const path = input.replaceAll("\\", "/");
      return path.endsWith(".env") || containsAny(path, SECRET_PATHS);
    },
  },
  {
    id: "MJG-HOOK-002",
    action: "deny",
    matches: (input) => containsAny(input, DOWNLOADERS) && containsAny(input, EXECUTORS),
  },
  {
    id: "MJG-HOOK-003",
    action: "deny",
    matches: (input) =>
      containsAny(input, ["powershell", "pwsh"]) &&
      containsAny(input, [" -enc ", " -encodedcommand ", " -e "]),
  },
  { id: "MJG-HOOK-004", action: "ask", matches: (input) => containsAny(input, DESTRUCTIVE) },
];

export function evaluateMockHook(
  toolName: string,
  toolInput: string,
  disabledRuleIds: string[],
): HookDecision {
  const started = performance.now();
  const input = toolInput.toLowerCase();
  const rule = RULES.find((r) => !disabledRuleIds.includes(r.id) && r.matches(input));
  return {
    action: rule?.action ?? "allow",
    ruleId: rule?.id ?? null,
    reasonKey: rule ? `rule.${rule.id}.body` : null,
    params: rule ? { tool: toolName } : {},
    degraded: false,
    elapsedUs: Math.max(1, Math.round((performance.now() - started) * 1000)),
  };
}
