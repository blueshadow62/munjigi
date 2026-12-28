use crate::types::{HookAction, HookDecision, IncidentResolution};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use ulid::Ulid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpoolEvent {
    pub id: String,
    pub timestamp: String,
    pub host_agent: String,
    pub tool_name: String,
    pub decision: HookDecision,
    #[serde(default)]
    pub resolved: bool,
    #[serde(default)]
    pub resolution: Option<IncidentResolution>,
}

pub fn munjigi_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        return std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("munjigi");
    }
    #[cfg(target_os = "macos")]
    {
        return std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library")
            .join("Application Support")
            .join("munjigi");
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        return std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .map(|h| h.join(".local").join("share"))
            })
            .unwrap_or_else(|| PathBuf::from("."))
            .join("munjigi");
    }
}

/// Write a single event file into the spool directory (CLI never opens SQLite).
/// Only spools actual Deny/Ask decisions — never normal Allow calls.
pub fn write_spool_event(
    host_agent: &str,
    tool_name: &str,
    decision: &HookDecision,
) -> Result<PathBuf, String> {
    if decision.action == HookAction::Allow {
        return Err("allow_not_spooled".to_string());
    }
    let dir = munjigi_data_dir().join("event_spool");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let id = Ulid::new().to_string();
    let ev = SpoolEvent {
        id: id.clone(),
        timestamp: Utc::now().to_rfc3339(),
        host_agent: host_agent.to_string(),
        tool_name: tool_name.to_string(),
        decision: decision.clone(),
        resolved: false,
        resolution: None,
    };
    let tmp = dir.join(format!("{id}.tmp"));
    let final_path = dir.join(format!("{id}.json"));
    let body = serde_json::to_string(&ev).map_err(|e| e.to_string())?;
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &final_path).map_err(|e| e.to_string())?;
    Ok(final_path)
}

/// Install Munjigi PreToolUse hook into Claude Code settings.json (args-style, 5s timeout).
/// Creates a timestamped backup before modifying.
pub fn install_claude_code_hook(
    settings_path: &Path,
    cli_exe_path: &Path,
    strict_mode: bool,
) -> Result<PathBuf, String> {
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut root: Value = if settings_path.exists() {
        let raw = fs::read_to_string(settings_path).map_err(|e| e.to_string())?;
        // Backup original settings
        let backup_dir = munjigi_data_dir().join("backups");
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        let ts = Utc::now().format("%Y%m%dT%H%M%SZ");
        let backup_path = backup_dir.join(format!("claude_settings_{ts}.json"));
        fs::write(&backup_path, &raw).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("invalid_settings_json: {e}"))?
    } else {
        json!({})
    };

    let cli_str = cli_exe_path.to_string_lossy().into_owned();
    let mut hook_obj = json!({
        "type": "command",
        "command": cli_str,
        "timeout": 5
    });
    if strict_mode {
        hook_obj["onFailure"] = json!("block");
    }

    let entry = json!({
        "matcher": ".*",
        "hooks": [hook_obj]
    });

    if !root.is_object() {
        return Err("settings_root_not_object".to_string());
    }
    let obj = root.as_object_mut().unwrap();
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("hooks_not_object")?;
    let pre = hooks
        .entry("PreToolUse")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or("PreToolUse_not_array")?;

    // Remove any existing Munjigi entries first (idempotent)
    pre.retain(|item| !item.to_string().contains("munjigi-cli"));
    pre.push(entry);

    let pretty = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    fs::write(settings_path, pretty).map_err(|e| e.to_string())?;
    Ok(settings_path.to_path_buf())
}

/// Cleanly remove ONLY Munjigi hook entries from Claude Code settings.json.
pub fn uninstall_claude_code_hook(settings_path: &Path) -> Result<bool, String> {
    if !settings_path.exists() {
        return Ok(false);
    }
    let raw = fs::read_to_string(settings_path).map_err(|e| e.to_string())?;
    let mut root: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mut removed = false;

    if let Some(pre) = root
        .get_mut("hooks")
        .and_then(|h| h.get_mut("PreToolUse"))
        .and_then(|p| p.as_array_mut())
    {
        let before = pre.len();
        pre.retain(|item| !item.to_string().contains("munjigi-cli"));
        removed = pre.len() != before;
    }

    if removed {
        let pretty = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
        fs::write(settings_path, pretty).map_err(|e| e.to_string())?;
    }
    Ok(removed)
}

/// Install Munjigi hook into Cursor `hooks.json` using Cursor's native `preToolUse` (camelCase) schema.
pub fn install_cursor_hook(settings_path: &Path, cli_exe_path: &Path) -> Result<PathBuf, String> {
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut root: Value = if settings_path.exists() {
        let raw = fs::read_to_string(settings_path).map_err(|e| e.to_string())?;
        let backup_dir = munjigi_data_dir().join("backups");
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        let ts = Utc::now().format("%Y%m%dT%H%M%SZ");
        let backup_path = backup_dir.join(format!("cursor_hooks_{ts}.json"));
        fs::write(&backup_path, &raw).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| format!("invalid_cursor_hooks_json: {e}"))?
    } else {
        json!({ "version": 1, "hooks": {} })
    };

    let cli_str = cli_exe_path.to_string_lossy().into_owned();
    let entry = json!({
        "command": cli_str,
        "timeout": 5
    });

    let obj = root.as_object_mut().ok_or("cursor_hooks_root_not_object")?;
    let hooks = obj
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or("hooks_not_object")?;
    let pre = hooks
        .entry("preToolUse")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or("preToolUse_not_array")?;

    pre.retain(|item| !item.to_string().contains("munjigi-cli"));
    pre.push(entry);

    let pretty = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    fs::write(settings_path, pretty).map_err(|e| e.to_string())?;
    Ok(settings_path.to_path_buf())
}

/// Cleanly remove ONLY Munjigi entries from Cursor `hooks.json` (`preToolUse`).
pub fn uninstall_cursor_hook(settings_path: &Path) -> Result<bool, String> {
    if !settings_path.exists() {
        return Ok(false);
    }
    let raw = fs::read_to_string(settings_path).map_err(|e| e.to_string())?;
    let mut root: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mut removed = false;

    if let Some(pre) = root
        .get_mut("hooks")
        .and_then(|h| h.get_mut("preToolUse"))
        .and_then(|p| p.as_array_mut())
    {
        let before = pre.len();
        pre.retain(|item| !item.to_string().contains("munjigi-cli"));
        removed = pre.len() != before;
    }

    if removed {
        let pretty = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
        fs::write(settings_path, pretty).map_err(|e| e.to_string())?;
    }
    Ok(removed)
}

/// Antigravity stores named groups directly at the root of hooks.json.
pub fn install_antigravity_hook(path: &Path, cli: &Path) -> Result<PathBuf, String> {
    update_antigravity_hook(path, Some(cli))?;
    Ok(path.to_owned())
}

pub fn uninstall_antigravity_hook(path: &Path) -> Result<bool, String> {
    update_antigravity_hook(path, None)
}

fn update_antigravity_hook(path: &Path, cli: Option<&Path>) -> Result<bool, String> {
    let original = match fs::read(path) {
        Ok(raw) => Some(raw),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    let mut groups: serde_json::Map<String, Value> = match &original {
        Some(raw) => serde_json::from_slice(raw).map_err(|e| format!("invalid_hooks_json: {e}"))?,
        None => serde_json::Map::new(),
    };
    const KEY: &str = "munjigi-guard";
    if let Some(cli) = cli {
        let group = json!({
            "enabled": true,
            "PreToolUse": [{"matcher": ".*", "hooks": [
                {"type": "command", "command": cli.to_str().ok_or("invalid_cli_path")?, "timeout": 5}
            ]}]
        });
        if groups.get(KEY) == Some(&group) {
            return Ok(false);
        }
        groups.insert(KEY.into(), group);
    } else if groups.remove(KEY).is_none() {
        return Ok(false);
    }
    if let Some(raw) = original {
        let dir = munjigi_data_dir().join("backups");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        fs::write(
            dir.join(format!("antigravity_hooks_{}.json", Ulid::new())),
            raw,
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(&groups).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())?;
    Ok(true)
}
