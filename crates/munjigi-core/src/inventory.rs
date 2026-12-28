use crate::scanner::scan_directory;
use crate::types::{
    ActionLevel, AgentCoverage, AgentSupportLevel, AssetDetail, AssetKind, AssetSummary,
    Capability, CapabilityKind,
};
use chrono::Utc;
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

fn user_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn claude_desktop_config_path(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        return std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"))
            .join("Claude")
            .join("claude_desktop_config.json");
    }
    #[cfg(target_os = "macos")]
    {
        return home
            .join("Library")
            .join("Application Support")
            .join("Claude")
            .join("claude_desktop_config.json");
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        return home
            .join(".config")
            .join("Claude")
            .join("claude_desktop_config.json");
    }
}

fn has_munjigi_hook(settings_path: &Path) -> bool {
    fs::read_to_string(settings_path)
        .map(|s| s.contains("munjigi-cli"))
        .unwrap_or(false)
}

struct Skill {
    host_agent: &'static str,
    name: String,
    path: PathBuf,
}

fn skills_root(host_agent: &'static str, skills_dir: &Path) -> Vec<Skill> {
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_dir() {
                return None;
            }
            Some(Skill {
                host_agent,
                name: entry.file_name().to_string_lossy().into_owned(),
                path,
            })
        })
        .collect()
}

/// The overview needs counts and hook state only. Never present unscanned skills as safe.
pub struct InventoryIndex {
    pub agents: Vec<AgentCoverage>,
    skills: Vec<Skill>,
    servers: Vec<AssetSummary>,
}

impl InventoryIndex {
    pub fn asset_count(&self) -> u32 {
        (self.skills.len() + self.servers.len()) as u32
    }

    pub fn scan(&self) -> Vec<AssetSummary> {
        let approvals = crate::remediation::load_approved_hashes();
        let now = Utc::now().to_rfc3339();
        let mut assets: Vec<_> = self
            .skills
            .par_iter()
            .map(|skill| {
                let Skill {
                    host_agent,
                    name,
                    path,
                } = skill;
                let scan = scan_directory(path);
                let action_level = if scan
                    .findings
                    .iter()
                    .any(|f| f.action_level == ActionLevel::Blocked)
                {
                    ActionLevel::Blocked
                } else if !scan.findings.is_empty() || !scan.parse_warnings.is_empty() {
                    ActionLevel::NeedsReview
                } else {
                    ActionLevel::Info
                };
                let mut caps: Vec<CapabilityKind> =
                    scan.capabilities.iter().map(|c| c.kind).collect();
                caps.dedup();
                let asset_id = format!("{host_agent}:skill:{name}");
                let approved = approvals.get(&asset_id).cloned();
                let final_action = if let Some(ref prev) = approved {
                    if prev != &scan.tree_hash && action_level == ActionLevel::Info {
                        ActionLevel::NeedsReview
                    } else {
                        action_level
                    }
                } else {
                    action_level
                };
                AssetSummary {
                    id: asset_id,
                    name: name.clone(),
                    kind: AssetKind::Skill,
                    host_agent: host_agent.to_string(),
                    content_hash: scan.tree_hash,
                    approved_hash: approved,
                    action_level: final_action,
                    capabilities: caps,
                    findings_count: scan.findings.len() as u32,
                    updated_at: now.clone(),
                }
            })
            .collect();
        assets.extend(self.servers.iter().cloned());
        assets
    }
}

/// Discover installed AI agents, hook coverage, and local skills/MCP assets on this PC.
pub fn discover_local_inventory() -> (Vec<AgentCoverage>, Vec<AssetSummary>) {
    let index = discover_inventory_index();
    let assets = index.scan();
    (index.agents, assets)
}

pub fn discover_inventory_index() -> InventoryIndex {
    let home = user_home();
    let mut skills = Vec::new();
    let mut servers = Vec::new();

    // 1. Claude Code
    let claude_dir = home.join(".claude");
    let claude_detected = claude_dir.exists();
    let claude_hook = has_munjigi_hook(&claude_dir.join("settings.json"));
    let claude_skills = skills_root("claude-code", &claude_dir.join("skills"));
    let claude_count = claude_skills.len() as u32;
    skills.extend(claude_skills);

    // 2. Shared ~/.agents/skills (used by multiple agents)
    let shared_skills = skills_root("shared-agents", &home.join(".agents").join("skills"));
    skills.extend(shared_skills);

    // 3. Codex
    let codex_dir = home.join(".codex");
    let codex_detected = codex_dir.exists();
    let codex_hook = has_munjigi_hook(&codex_dir.join("hooks.json"));
    let codex_skills = skills_root("codex", &codex_dir.join("skills"));
    let codex_count = codex_skills.len() as u32;
    skills.extend(codex_skills);

    // 4. Cursor
    let cursor_dir = home.join(".cursor");
    let cursor_detected = cursor_dir.exists();
    let cursor_hook = has_munjigi_hook(&cursor_dir.join("hooks.json"));
    let cursor_skills = skills_root("cursor", &cursor_dir.join("skills"));
    let cursor_count = cursor_skills.len() as u32;
    skills.extend(cursor_skills);

    // 5. Antigravity CLI (agy)
    let agy_dir = home.join(".gemini/config");
    let agy_detected = agy_dir.is_dir()
        || std::env::var_os("PATH").is_some_and(|path| {
            std::env::split_paths(&path)
                .filter(|dir| dir.is_absolute())
                .any(|dir| {
                    dir.join(format!("agy{}", std::env::consts::EXE_SUFFIX))
                        .is_file()
                })
        });
    let agy_hook = fs::read_to_string(agy_dir.join("hooks.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .is_some_and(|root| {
            root.get("munjigi-guard").is_some() || root.to_string().contains("munjigi-cli")
        });
    let agy_skills = skills_root("antigravity-cli", &agy_dir.join("skills"));
    let agy_count = agy_skills.len() as u32;
    skills.extend(agy_skills);

    // 6. Claude Desktop MCP config check
    let claude_desktop_cfg = claude_desktop_config_path(&home);
    if let Ok(raw) = fs::read_to_string(&claude_desktop_cfg) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(configured) = json.get("mcpServers").and_then(|m| m.as_object()) {
                let now = Utc::now().to_rfc3339();
                for name in configured.keys() {
                    servers.push(AssetSummary {
                        id: format!("claude-desktop:mcp:{name}"),
                        name: name.clone(),
                        kind: AssetKind::McpServer,
                        host_agent: "claude-desktop".to_string(),
                        content_hash: "config-entry".to_string(),
                        approved_hash: None,
                        action_level: ActionLevel::Info,
                        capabilities: vec![CapabilityKind::ShellExec],
                        findings_count: 0,
                        updated_at: now.clone(),
                    });
                }
            }
        }
    }

    let coverage = vec![
        AgentCoverage {
            agent_id: "claude-code".to_string(),
            display_name: "Claude Code".to_string(),
            detected: claude_detected,
            hook_installed: claude_hook,
            support_level: AgentSupportLevel::Block,
            asset_count: claude_count,
        },
        AgentCoverage {
            agent_id: "codex".to_string(),
            display_name: "Codex".to_string(),
            detected: codex_detected,
            hook_installed: codex_hook,
            support_level: AgentSupportLevel::Block,
            asset_count: codex_count,
        },
        AgentCoverage {
            agent_id: "cursor".to_string(),
            display_name: "Cursor".to_string(),
            detected: cursor_detected,
            hook_installed: cursor_hook,
            support_level: AgentSupportLevel::Block,
            asset_count: cursor_count,
        },
        AgentCoverage {
            agent_id: "antigravity-cli".to_string(),
            display_name: "Antigravity CLI (agy)".to_string(),
            detected: agy_detected,
            hook_installed: agy_hook,
            support_level: AgentSupportLevel::Block,
            asset_count: agy_count,
        },
    ];

    InventoryIndex {
        agents: coverage,
        skills,
        servers,
    }
}

/// Resolve an asset ID back to its local directory and return full capabilities & findings.
pub fn get_asset_detail(id: &str) -> Option<AssetDetail> {
    let home = user_home();
    let parts: Vec<&str> = id.splitn(3, ':').collect();
    if parts.len() != 3 {
        return None;
    }
    let (host, kind_str, name) = (parts[0], parts[1], parts[2]);
    if kind_str == "skill" {
        let dir = match host {
            "claude-code" => home.join(".claude").join("skills").join(name),
            "shared-agents" => home.join(".agents").join("skills").join(name),
            "codex" => home.join(".codex").join("skills").join(name),
            "cursor" => home.join(".cursor").join("skills").join(name),
            "antigravity-cli" => home
                .join(".gemini")
                .join("config")
                .join("skills")
                .join(name),
            _ => return None,
        };
        if !dir.is_dir() {
            return None;
        }
        let scan = scan_directory(&dir);
        let action_level = if scan
            .findings
            .iter()
            .any(|f| f.action_level == ActionLevel::Blocked)
        {
            ActionLevel::Blocked
        } else if !scan.findings.is_empty() || !scan.parse_warnings.is_empty() {
            ActionLevel::NeedsReview
        } else {
            ActionLevel::Info
        };
        let mut cap_kinds: Vec<CapabilityKind> = scan.capabilities.iter().map(|c| c.kind).collect();
        cap_kinds.dedup();
        let approved = crate::remediation::load_approved_hashes().remove(id);
        let final_action = if let Some(ref prev) = approved {
            if prev != &scan.tree_hash && action_level == ActionLevel::Info {
                ActionLevel::NeedsReview
            } else {
                action_level
            }
        } else {
            action_level
        };
        return Some(AssetDetail {
            summary: AssetSummary {
                id: id.to_string(),
                name: name.to_string(),
                kind: AssetKind::Skill,
                host_agent: host.to_string(),
                content_hash: scan.tree_hash,
                approved_hash: approved,
                action_level: final_action,
                capabilities: cap_kinds,
                findings_count: scan.findings.len() as u32,
                updated_at: Utc::now().to_rfc3339(),
            },
            source_label: dir.to_string_lossy().into_owned(),
            capabilities: scan.capabilities,
            findings: scan.findings,
            parse_warnings: scan.parse_warnings,
        });
    }
    if kind_str == "mcp" && host == "claude-desktop" {
        return Some(AssetDetail {
            summary: AssetSummary {
                id: id.to_string(),
                name: name.to_string(),
                kind: AssetKind::McpServer,
                host_agent: host.to_string(),
                content_hash: "config-entry".to_string(),
                approved_hash: None,
                action_level: ActionLevel::Info,
                capabilities: vec![CapabilityKind::ShellExec],
                findings_count: 0,
                updated_at: Utc::now().to_rfc3339(),
            },
            source_label: "claude_desktop_config.json".to_string(),
            capabilities: vec![Capability {
                kind: CapabilityKind::ShellExec,
                scope: format!("MCP server `{name}`"),
            }],
            findings: Vec::new(),
            parse_warnings: Vec::new(),
        });
    }
    None
}
