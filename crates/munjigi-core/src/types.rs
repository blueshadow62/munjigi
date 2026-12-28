use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub checked_at: String,
}

/// Schema version for IPC contract & policy snapshots.
pub const CONTRACT_VERSION: u32 = 1;

/// Action-oriented 3-tier verdict (replaces opaque 0-100 scores).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionLevel {
    Blocked,
    NeedsReview,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleLane {
    /// Auto-block eligible (stable rules)
    Enforce,
    /// Review/warn only (experimental rules)
    Hunt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectionStatus {
    Protected,
    Degraded,
    Paused,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentSupportLevel {
    Block,
    LogOnly,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCoverage {
    pub agent_id: String,
    pub display_name: String,
    pub detected: bool,
    pub hook_installed: bool,
    pub support_level: AgentSupportLevel,
    pub asset_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub contract_version: u32,
    pub status: ProtectionStatus,
    pub last_health_check_at: Option<String>,
    pub pending_incidents_count: u32,
    pub blocked_today_count: u32,
    pub total_assets_count: u32,
    /// Interruption metric: prompts per 1,000 tool calls
    pub prompts_per_1k_calls: f64,
    pub agents: Vec<AgentCoverage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    Skill,
    McpServer,
    Hook,
    Plugin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityKind {
    FileRead,
    FileWrite,
    ShellExec,
    NetworkAccess,
    SecretAccess,
    BrowserControl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    pub kind: CapabilityKind,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub id: String,
    pub rule_id: String,
    pub lane: RuleLane,
    pub severity: Severity,
    pub confidence: Confidence,
    pub action_level: ActionLevel,
    /// Structured params for i18n message interpolation (redacted by backend)
    pub params: BTreeMap<String, String>,
    /// Bounded, redacted plain-text excerpt (never rendered as HTML)
    pub excerpt: String,
    pub excerpt_truncated: bool,
    pub relative_path: Option<String>,
    pub line: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetSummary {
    pub id: String,
    pub name: String,
    pub kind: AssetKind,
    pub host_agent: String,
    /// Whole-folder tree SHA-256 hash (catches bundled script changes)
    pub content_hash: String,
    pub approved_hash: Option<String>,
    pub action_level: ActionLevel,
    pub capabilities: Vec<CapabilityKind>,
    pub findings_count: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetDetail {
    pub summary: AssetSummary,
    pub source_label: String,
    pub capabilities: Vec<Capability>,
    pub findings: Vec<Finding>,
    pub parse_warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentKind {
    HookBlocked,
    HookAsk,
    HashChanged,
    ScanFinding,
    ConfigModified,
    ProtectionDegraded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentResolution {
    AllowThisVersion,
    BlockAndQuarantine,
    Rollback,
    Dismiss,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanticDiffItem {
    pub kind: String,
    pub label_key: String,
    pub params: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentSummary {
    pub id: String,
    pub kind: IncidentKind,
    pub action_level: ActionLevel,
    pub title_rule_id: String,
    pub params: BTreeMap<String, String>,
    pub asset_id: Option<String>,
    pub content_hash: String,
    pub created_at: String,
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentDetail {
    pub summary: IncidentSummary,
    pub findings: Vec<Finding>,
    pub semantic_diff: Vec<SemanticDiffItem>,
    pub raw_diff_preview: Option<String>,
    pub raw_diff_truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicySnapshot {
    pub contract_version: u32,
    pub updated_at: String,
    pub locale: String,
    pub strict_mode: bool,
    pub paused_until: Option<String>,
    /// Allowed specific content hashes (never global allow-all)
    pub allowed_hashes: Vec<String>,
    pub disabled_rule_ids: Vec<String>,
}

impl Default for PolicySnapshot {
    fn default() -> Self {
        Self {
            contract_version: CONTRACT_VERSION,
            updated_at: "2026-12-25T00:00:00Z".to_string(),
            locale: "ko".to_string(),
            strict_mode: false,
            paused_until: None,
            allowed_hashes: Vec::new(),
            disabled_rule_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookAction {
    Allow,
    Deny,
    Ask,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookDecision {
    pub action: HookAction,
    pub rule_id: Option<String>,
    pub reason_key: Option<String>,
    pub params: BTreeMap<String, String>,
    pub degraded: bool,
    pub elapsed_us: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateChangedEvent {
    pub topic: String,
    pub revision: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentRaisedEvent {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiAnalyzerInfo {
    pub id: String,
    pub display_name: String,
    pub available: bool,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepAnalysisResult {
    pub analyzer_id: String,
    pub verdict: ActionLevel,
    pub explanation: String,
    pub analyzed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineEntry {
    pub id: String,
    pub asset_id: String,
    pub name: String,
    pub kind: AssetKind,
    pub host_agent: String,
    pub original_path: String,
    pub quarantined_at: String,
}
