use crate::scanner::scan_directory;
use crate::types::{
    ActionLevel, AgentCoverage, AgentSupportLevel, AssetDetail, AssetKind, AssetSummary,
    Capability, CapabilityKind,
};
use chrono::Utc;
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

fn scan_skills_root(host_agent: &str, skills_dir: &Path) -> Vec<AssetSummary> {
    let mut out = Vec::new();
    let entries = match fs::read_dir(skills_dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    let now = Utc::now().to_rfc3339();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let scan = scan_directory(&path);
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
        let mut caps: Vec<CapabilityKind> = scan.capabilities.iter().map(|c| c.kind).collect();
        caps.dedup();
        let asset_id = format!("{host_agent}:skill:{name}");
        let approved = crate::remediation::load_approved_hashes().remove(&asset_id);
        let final_action = if let Some(ref prev) = approved {
            if prev != &scan.tree_hash && action_level == ActionLevel::Info {
                ActionLevel::NeedsReview
            } else {
                action_level
            }
        } else {
            action_level
        };
        out.push(AssetSummary {
            id: asset_id,
            name,
            kind: AssetKind::Skill,
            host_agent: host_agent.to_string(),
            content_hash: scan.tree_hash,
            approved_hash: approved,
            action_level: final_action,
            capabilities: caps,
            findings_count: scan.findings.len() as u32,
            updated_at: now.clone(),
        });
    }
    out
}

/// Discover installed AI agents, hook coverage, and local skills/MCP assets on this PC.
pub fn discover_local_inventory() -> (Vec<AgentCoverage>, Vec<AssetSummary>) {
    let home = user_home();
    let mut assets = Vec::new();

    // 1. Claude Code
    let claude_dir = home.join(".claude");
    let claude_detected = claude_dir.exists();
    let claude_hook = has_munjigi_hook(&claude_dir.join("settings.json"));
    let claude_skills = scan_skills_root("claude-code", &claude_dir.join("skills"));
    let claude_count = claude_skills.len() as u32;
    assets.extend(claude_skills);

    // 2. Shared ~/.agents/skills (used by multiple agents)
    let shared_skills = scan_skills_root("shared-agents", &home.join(".agents").join("skills"));
    assets.extend(shared_skills);

    // 3. Codex
    let codex_dir = home.join(".codex");
    let codex_detected = codex_dir.exists();
    let codex_hook = has_munjigi_hook(&codex_dir.join("hooks.json"));
    let codex_skills = scan_skills_root("codex", &codex_dir.join("skills"));
    let codex_count = codex_skills.len() as u32;
    assets.extend(codex_skills);

    // 4. Cursor
    let cursor_dir = home.join(".cursor");
    let cursor_detected = cursor_dir.exists();
    let cursor_hook = has_munjigi_hook(&cursor_dir.join("hooks.json"));
    let cursor_skills = scan_skills_root("cursor", &cursor_dir.join("skills"));
    let cursor_count = cursor_skills.len() as u32;
    assets.extend(cursor_skills);

    // 5. Gemini / Antigravity
    let gemini_dir = home.join(".gemini");
    let gemini_detected = gemini_dir.exists();
    let gemini_skills = scan_skills_root("gemini-cli", &gemini_dir.join("config").join("skills"));
    let gemini_count = gemini_skills.len() as u32;
    assets.extend(gemini_skills);

    // 6. Claude Desktop MCP config check
    let claude_desktop_cfg = claude_desktop_config_path(&home);
    if let Ok(raw) = fs::read_to_string(&claude_desktop_cfg) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(servers) = json.get("mcpServers").and_then(|m| m.as_object()) {
                let now = Utc::now().to_rfc3339();
                for (name, _) in servers {
                    assets.push(AssetSummary {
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
            agent_id: "gemini-cli".to_string(),
            display_name: "Gemini / Antigravity".to_string(),
            detected: gemini_detected,
            hook_installed: false,
            support_level: AgentSupportLevel::LogOnly,
            asset_count: gemini_count,
        },
    ];

    (coverage, assets)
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
            "gemini-cli" => home.join(".gemini").join("config").join("skills").join(name),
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
