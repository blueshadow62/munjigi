import { invoke, isTauri } from "@tauri-apps/api/core";
import {
  CONTRACT_VERSION,
  type AiAnalyzerInfo,
  type AssetDetail,
  type AssetSummary,
  type DeepAnalysisResult,
  type ExposedSecret,
  type HookDecision,
  type IncidentDetail,
  type IncidentResolution,
  type IncidentSummary,
  type Overview,
  type PolicySnapshot,
  type PromoteSkillArgs,
  type QuarantineEntry,
  type RedactionResult,
  type UpdateCheckResult,
} from "../bindings";

export interface ChatMessage {
  role: "user" | "assistant";
  content: string;
}

export interface ChatReply {
  analyzerId: string;
  content: string;
  repliedAt: string;
}

/** 명령 이름과 인자는 `app/src-tauri/src/lib.rs`의 #[tauri::command]와 맞춘다. */
export interface Commands {
  chat_with_ai: {
    args: { analyzerId: string; message: string; history: ChatMessage[]; contextSummary: string | null; locale: string };
    result: ChatReply;
  };
  get_overview: { args: Record<string, never>; result: Overview };
  list_assets: { args: Record<string, never>; result: AssetSummary[] };
  get_asset: { args: { id: string }; result: AssetDetail };
  scan_local_folder: { args: { path: string }; result: AssetDetail };
  scan_github: { args: { url: string }; result: AssetDetail };
  /** GitHub 주소, npx·uvx·pip 설치 명령, 폴더 경로를 받는다. 명령을 실행하지는 않는다. */
  scan_target_input: { args: { input: string }; result: AssetDetail };
  list_ai_analyzers: { args: Record<string, never>; result: AiAnalyzerInfo[] };
  deep_analyze_with_ai: {
    args: { analyzerId: string; assetName: string; summaryText: string; locale: string };
    result: DeepAnalysisResult;
  };
  list_incidents: { args: Record<string, never>; result: IncidentSummary[] };
  get_incident: { args: { id: string }; result: IncidentDetail };
  /** 백엔드는 허용과 확인 완료를 처리한다. 나머지는 기록에 그친다(`features.resolutions`). */
  resolve_incident: {
    args: { id: string; contentHash: string; resolution: IncidentResolution };
    result: null;
  };
  test_hook_rule: { args: { toolName: string; toolInput: string }; result: HookDecision };
  get_policy: { args: Record<string, never>; result: PolicySnapshot };
  set_policy: { args: { policy: PolicySnapshot }; result: PolicySnapshot };
  /** 고친 설정 파일의 경로를 돌려준다. */
  install_agent_hook: { args: { agentId: string; strictMode: boolean }; result: string };
  /** 제거할 연결이 없었으면 false. */
  uninstall_agent_hook: { args: { agentId: string }; result: boolean };
  promote_skill_to_global: { args: PromoteSkillArgs; result: string };
  quarantine_asset: { args: { assetId: string }; result: QuarantineEntry };
  list_quarantined: { args: Record<string, never>; result: QuarantineEntry[] };
  /** 되돌려 놓은 경로를 돌려준다. */
  restore_quarantined: { args: { quarantineId: string }; result: string };
  delete_asset_permanently: { args: { assetId: string }; result: boolean };
  delete_quarantined_permanently: { args: { quarantineId: string }; result: boolean };
  /** 스킬 폴더의 해시를 승인 기준으로 저장한다. 결과는 `list_assets`의 approvedHash로 돌아온다. */
  approve_asset_hash: { args: { assetId: string; contentHash: string }; result: null };
  scan_exposed_secrets: { args: Record<string, never>; result: ExposedSecret[] };
  /** 원본을 백업한 뒤 키를 가린다. 백업 파일에는 원래 키가 그대로 들어 있다. */
  redact_secrets_in_config: { args: { filePath: string }; result: RedactionResult };
  get_atr_rule_count: { args: Record<string, never>; result: number };
  check_for_updates: { args: Record<string, never>; result: UpdateCheckResult };
  get_pc_posture: { args: Record<string, never>; result: Record<string, string> };
  /** 점검 항목 이름만 받는다. 열 설정 주소는 백엔드에 고정돼 있다. */
  open_security_settings: { args: { check: string }; result: null };
}

export type CommandName = keyof Commands;
export type CommandHandlers = {
  [C in CommandName]: (args: Commands[C]["args"]) => Commands[C]["result"];
};

export const isDemo = !isTauri();

/**
 * 실제 앱에서 백엔드가 수행하지 못하는 조치를 성공한 것처럼 보이지 않게 한다.
 * `resolve_incident`가 격리와 되돌리기를 처리하게 되면 여기를 고친다.
 */
export const features: {
  githubScan: boolean;
  resolutions: ReadonlySet<IncidentResolution>;
} = {
  githubScan: true,
  resolutions: new Set(
    isDemo
      ? ["allow_this_version", "block_and_quarantine", "rollback", "dismiss"]
      : ["allow_this_version", "dismiss"],
  ),
};

async function call<C extends CommandName>(
  command: C,
  args: Commands[C]["args"],
): Promise<Commands[C]["result"]> {
  if (!isDemo) return invoke<Commands[C]["result"]>(command, args);
  // 데모 데이터가 실제 앱에서 읽히지 않도록 필요할 때만 불러온다.
  const { runMock } = await import("./mock");
  return runMock(command, args);
}

function assertContract<T extends { contractVersion: number }>(value: T): T {
  if (value.contractVersion !== CONTRACT_VERSION) {
    throw new Error(`contract_version_mismatch: ${value.contractVersion} != ${CONTRACT_VERSION}`);
  }
  return value;
}

export const ipc = {
  chatWithAi: (args: Commands["chat_with_ai"]["args"]) => call("chat_with_ai", args),
  openTrustedUrl: (url: string) => invoke<void>("open_trusted_url", { url }),
  getOverview: async () => assertContract(await call("get_overview", {})),
  listAssets: () => call("list_assets", {}),
  getAsset: (id: string) => call("get_asset", { id }),
  scanLocalFolder: (path: string) => call("scan_local_folder", { path }),
  scanGithub: (url: string) => call("scan_github", { url }),
  scanTargetInput: (input: string) => call("scan_target_input", { input }),
  listAiAnalyzers: () => call("list_ai_analyzers", {}),
  deepAnalyzeWithAi: (args: Commands["deep_analyze_with_ai"]["args"]) =>
    call("deep_analyze_with_ai", args),
  listIncidents: () => call("list_incidents", {}),
  getIncident: (id: string) => call("get_incident", { id }),
  resolveIncident: (id: string, contentHash: string, resolution: IncidentResolution) => {
    if (!features.resolutions.has(resolution)) {
      return Promise.reject(new Error(`unsupported_resolution: ${resolution}`));
    }
    return call("resolve_incident", { id, contentHash, resolution });
  },
  testHookRule: (toolName: string, toolInput: string) =>
    call("test_hook_rule", { toolName, toolInput }),
  getPolicy: async () => assertContract(await call("get_policy", {})),
  /** 다른 곳에서 바뀐 값을 덮어쓰지 않도록 저장 직전에 최신 정책을 다시 읽는다. */
  patchPolicy: async (
    patch: Partial<Pick<PolicySnapshot, "locale" | "strictMode" | "pausedUntil">>,
  ) => {
    const current = assertContract(await call("get_policy", {}));
    return call("set_policy", { policy: { ...current, ...patch } });
  },
  /** 엄격 모드 설정이 화면의 옛 값과 다를 수 있어 연결 직전에 정책을 다시 읽는다. */
  installAgentHook: async (agentId: string) => {
    const { strictMode } = assertContract(await call("get_policy", {}));
    return call("install_agent_hook", { agentId, strictMode });
  },
  uninstallAgentHook: (agentId: string) => call("uninstall_agent_hook", { agentId }),
  promoteSkillToGlobal: (args: PromoteSkillArgs) => call("promote_skill_to_global", args),
  quarantineAsset: (assetId: string) => call("quarantine_asset", { assetId }),
  listQuarantined: () => call("list_quarantined", {}),
  restoreQuarantined: (quarantineId: string) => call("restore_quarantined", { quarantineId }),
  deleteAssetPermanently: (assetId: string) => call("delete_asset_permanently", { assetId }),
  deleteQuarantinedPermanently: (quarantineId: string) =>
    call("delete_quarantined_permanently", { quarantineId }),
  approveAssetHash: (assetId: string, contentHash: string) =>
    call("approve_asset_hash", { assetId, contentHash }),
  scanExposedSecrets: () => call("scan_exposed_secrets", {}),
  redactSecretsInConfig: (filePath: string) => call("redact_secrets_in_config", { filePath }),
  getAtrRuleCount: () => call("get_atr_rule_count", {}),
  checkForUpdates: () => call("check_for_updates", {}),
  getPcPosture: () => call("get_pc_posture", {}),
  openSecuritySettings: (check: string) => call("open_security_settings", { check }),
};

export type DemoScenario = "review" | "normal" | "degraded" | "paused" | "disabled" | "offline";
export const DEMO_SCENARIOS: readonly DemoScenario[] = [
  "review",
  "normal",
  "degraded",
  "paused",
  "disabled",
  "offline",
];

export async function setDemoScenario(scenario: DemoScenario) {
  if (!isDemo) return;
  const mock = await import("./mock");
  mock.setScenario(scenario);
}

export function errorText(error: unknown): string {
  if (error instanceof Error) return error.message;
  return typeof error === "string" ? error : JSON.stringify(error);
}
