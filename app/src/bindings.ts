/**
 * `crates/munjigi-core/src/types.rs`와 1:1로 맞춘 타입.
 * Rust 쪽 계약이 바뀌면 이 파일과 CONTRACT_VERSION을 함께 고친다.
 * Rust `Option<T>`는 필드를 생략하지 않고 null로 직렬화되므로 `T | null`로 적는다.
 */
export const CONTRACT_VERSION = 1;

export interface UpdateCheckResult {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseUrl: string;
  checkedAt: string;
}

export type ActionLevel = "blocked" | "needs_review" | "info";
export type Severity = "critical" | "high" | "medium" | "low";
export type Confidence = "high" | "medium" | "low";
export type RuleLane = "enforce" | "hunt";
export type ProtectionStatus = "protected" | "degraded" | "paused" | "disabled";
export type AgentSupportLevel = "block" | "log_only" | "unsupported";

export interface AgentCoverage {
  agentId: string;
  displayName: string;
  detected: boolean;
  hookInstalled: boolean;
  supportLevel: AgentSupportLevel;
  assetCount: number;
}

export interface Overview {
  contractVersion: number;
  status: ProtectionStatus;
  lastHealthCheckAt: string | null;
  pendingIncidentsCount: number;
  blockedTodayCount: number;
  totalAssetsCount: number;
  promptsPer1kCalls: number;
  agents: AgentCoverage[];
}

export type AssetKind = "skill" | "mcp_server" | "hook" | "plugin";
export type CapabilityKind =
  | "file_read"
  | "file_write"
  | "shell_exec"
  | "network_access"
  | "secret_access"
  | "browser_control";

export interface Capability {
  kind: CapabilityKind;
  scope: string;
}

export type Params = Record<string, string>;

export interface Finding {
  id: string;
  ruleId: string;
  lane: RuleLane;
  severity: Severity;
  confidence: Confidence;
  actionLevel: ActionLevel;
  params: Params;
  excerpt: string;
  excerptTruncated: boolean;
  relativePath: string | null;
  line: number | null;
}

export type PromoteSkillArgs = {
  assetId: string;
  copyOnly: boolean;
};

export interface AssetSummary {
  id: string;
  name: string;
  kind: AssetKind;
  hostAgent: string;
  contentHash: string;
  approvedHash: string | null;
  actionLevel: ActionLevel;
  capabilities: CapabilityKind[];
  findingsCount: number;
  updatedAt: string;
}

export interface AssetDetail {
  summary: AssetSummary;
  sourceLabel: string;
  capabilities: Capability[];
  findings: Finding[];
  parseWarnings: string[];
}

export type IncidentKind =
  | "hook_blocked"
  | "hook_ask"
  | "hash_changed"
  | "scan_finding"
  | "config_modified"
  | "protection_degraded";

export type IncidentResolution =
  | "allow_this_version"
  | "block_and_quarantine"
  | "rollback"
  | "dismiss";

export interface SemanticDiffItem {
  kind: string;
  labelKey: string;
  params: Params;
}

export interface IncidentSummary {
  id: string;
  kind: IncidentKind;
  actionLevel: ActionLevel;
  titleRuleId: string;
  params: Params;
  assetId: string | null;
  contentHash: string;
  createdAt: string;
  resolved: boolean;
}

export interface IncidentDetail {
  summary: IncidentSummary;
  findings: Finding[];
  semanticDiff: SemanticDiffItem[];
  rawDiffPreview: string | null;
  rawDiffTruncated: boolean;
}

export interface PolicySnapshot {
  contractVersion: number;
  updatedAt: string;
  locale: string;
  strictMode: boolean;
  pausedUntil: string | null;
  allowedHashes: string[];
  disabledRuleIds: string[];
}

export type HookAction = "allow" | "deny" | "ask";

export interface HookDecision {
  action: HookAction;
  ruleId: string | null;
  reasonKey: string | null;
  params: Params;
  degraded: boolean;
  elapsedUs: number;
}

export interface StateChangedEvent {
  topic: string;
  revision: number;
}

export interface IncidentRaisedEvent {
  id: string;
}

export interface AiAnalyzerInfo {
  id: string;
  displayName: string;
  available: boolean;
  version: string | null;
}

export interface DeepAnalysisResult {
  analyzerId: string;
  verdict: ActionLevel;
  explanation: string;
  analyzedAt: string;
}

export interface QuarantineEntry {
  id: string;
  assetId: string;
  name: string;
  kind: AssetKind;
  hostAgent: string;
  originalPath: string;
  quarantinedAt: string;
}

/** `crates/munjigi-core/src/remediation.rs`의 타입. maskedPreview는 백엔드가 키를 가린 뒤 보낸다. */
export interface ExposedSecret {
  id: string;
  filePath: string;
  line: number;
  secretKind: string;
  maskedPreview: string;
}

export interface RedactionResult {
  filePath: string;
  backupPath: string;
  redactedCount: number;
}
