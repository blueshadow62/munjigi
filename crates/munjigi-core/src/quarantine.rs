use crate::hooks::munjigi_data_dir;
use crate::types::{AssetKind, QuarantineEntry};
use chrono::Utc;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use ulid::Ulid;
use walkdir::WalkDir;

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

fn is_safe_segment(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains(':')
}

/// Strictly resolve an asset ID to a verified skill directory inside a known AI skills root.
pub fn resolve_skill_dir(asset_id: &str) -> Result<(String, String, PathBuf), String> {
    let parts: Vec<&str> = asset_id.splitn(3, ':').collect();
    if parts.len() != 3 || parts[1] != "skill" {
        return Err("invalid_skill_asset_id".to_string());
    }
    let (host, name) = (parts[0], parts[2]);
    if !is_safe_segment(name) {
        return Err("unsafe_asset_name".to_string());
    }
    let home = user_home();
    let root = match host {
        "claude-code" => home.join(".claude").join("skills"),
        "shared-agents" => home.join(".agents").join("skills"),
        "codex" => home.join(".codex").join("skills"),
        "cursor" => home.join(".cursor").join("skills"),
        "antigravity-cli" => home.join(".gemini").join("config").join("skills"),
        _ => return Err(format!("unsupported_host: {host}")),
    };
    let target = root.join(name);
    if is_link(&root)? || is_link(&target)? {
        return Err("path_escape_blocked".into());
    }
    if !target.is_dir() {
        return Err("skill_dir_not_found".to_string());
    }
    let canon_root = fs::canonicalize(&root).map_err(|e| e.to_string())?;
    let canon_target = fs::canonicalize(&target).map_err(|e| e.to_string())?;
    if !canon_target.starts_with(&canon_root) || canon_target == canon_root {
        return Err("path_escape_blocked".to_string());
    }
    Ok((host.to_string(), name.to_string(), canon_target))
}

fn is_link(path: &Path) -> Result<bool, String> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.to_string()),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & REPARSE_POINT != 0 {
            return Ok(true);
        }
    }
    Ok(meta.is_symlink())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    // Reserve a new directory. Never merge trees or overwrite a competing copy.
    fs::create_dir(dst).map_err(|e| e.to_string())?;
    let result = (|| -> std::io::Result<()> {
        for item in WalkDir::new(src)
            .follow_links(false)
            .follow_root_links(false)
            .min_depth(1)
        {
            let entry = item?;
            let out = dst.join(
                entry
                    .path()
                    .strip_prefix(src)
                    .map_err(std::io::Error::other)?,
            );
            if entry.file_type().is_dir() {
                fs::create_dir(out)?;
            } else if entry.file_type().is_file() {
                let mut input = fs::File::open(entry.path())?;
                let mut output = fs::File::create_new(out)?;
                std::io::copy(&mut input, &mut output)?;
                output.set_permissions(input.metadata()?.permissions())?;
            } else {
                return Err(std::io::Error::other("unsupported_skill_entry"));
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(dst);
    }
    result.map_err(|e| e.to_string())
}

fn rename_directory(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{renameat_with, RenameFlags, CWD};
        renameat_with(CWD, src, CWD, dst, RenameFlags::NOREPLACE).map_err(Into::into)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        // Windows does not replace an existing directory on rename.
        fs::rename(src, dst)
    }
}

fn move_dir(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    match rename_directory(src, dst) {
        Ok(()) => return Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {}
        Err(e) => return Err(e.to_string()),
    }
    copy_dir_recursive(src, dst)?;
    fs::remove_dir_all(src).map_err(|e| e.to_string())
}

/// Promote a local skill without granting approval to any new file contents.
pub fn promote_skill_to_global(asset_id: &str, copy_only: bool) -> Result<String, String> {
    if asset_id.starts_with("shared-agents:skill:") {
        return Err("already_global_skill".into());
    }
    let (_, name, src) = resolve_skill_dir(asset_id)?;
    let agents = user_home().join(".agents");
    let root = agents.join("skills");
    if is_link(&agents)? || is_link(&root)? {
        return Err("path_escape_blocked".into());
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let display_path = root.join(&name);
    let root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let dst = root.join(&name);
    if root.starts_with(&src) || src.starts_with(&root) {
        return Err("path_escape_blocked".into());
    }
    match fs::symlink_metadata(&dst) {
        Ok(_) => return Err("global_skill_already_exists".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    for item in WalkDir::new(&src)
        .follow_root_links(false)
        .follow_links(false)
    {
        let entry = item.map_err(|e| e.to_string())?;
        if is_link(entry.path())? || !(entry.file_type().is_file() || entry.file_type().is_dir()) {
            return Err("unsupported_skill_entry".into());
        }
    }
    let global_id = format!("shared-agents:skill:{name}");
    let _guard = crate::remediation::APPROVAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let mut approvals = crate::remediation::read_approvals()?;
    let previous = approvals.remove(&global_id);
    let approved = approvals.get(asset_id).cloned();
    if let Some(hash) = &approved {
        approvals.insert(global_id, hash.clone());
        if !copy_only {
            approvals.remove(asset_id);
        }
    }
    if copy_only {
        copy_dir_recursive(&src, &dst)?;
    } else {
        move_dir(&src, &dst)?;
    }
    if approved.is_some() || previous.is_some() {
        if let Err(error) = crate::remediation::save_approvals(&approvals) {
            let undo = if copy_only {
                fs::remove_dir_all(&dst).map_err(|e| e.to_string())
            } else {
                move_dir(&dst, &src)
            };
            undo.map_err(|e| format!("promotion_rollback_failed: {error}, {e}"))?;
            return Err(error);
        }
    }
    Ok(display_path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod promotion_tests {
    use super::*;

    #[test]
    fn rejects_global_and_unsafe_sources() {
        for (id, error) in [
            ("shared-agents:skill:example", "already_global_skill"),
            ("codex:skill:../example", "unsafe_asset_name"),
            (r"cursor:skill:foo\bar", "unsafe_asset_name"),
            ("claude-code:skill:..", "unsafe_asset_name"),
            ("antigravity-cli:mcp:demo", "invalid_skill_asset_id"),
            ("unknown:skill:demo", "unsupported_host: unknown"),
        ] {
            assert_eq!(promote_skill_to_global(id, false).unwrap_err(), error);
        }
    }
}

fn quarantine_root() -> PathBuf {
    munjigi_data_dir().join("quarantine")
}

/// Move a skill folder (or remove an MCP entry with full backup) into Munjigi quarantine.
pub fn quarantine_asset(asset_id: &str) -> Result<QuarantineEntry, String> {
    let qid = Ulid::new().to_string();
    let qdir = quarantine_root().join(&qid);
    fs::create_dir_all(&qdir).map_err(|e| e.to_string())?;

    let parts: Vec<&str> = asset_id.splitn(3, ':').collect();
    if parts.len() == 3 && parts[0] == "claude-desktop" && parts[1] == "mcp" {
        let name = parts[2];
        if !is_safe_segment(name) {
            return Err("unsafe_mcp_name".to_string());
        }
        let cfg_path = claude_desktop_config_path(&user_home());
        let raw = fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
        let mut root: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let removed_entry = root
            .get_mut("mcpServers")
            .and_then(|m| m.as_object_mut())
            .and_then(|obj| obj.remove(name))
            .ok_or_else(|| "mcp_entry_not_found".to_string())?;

        fs::write(
            qdir.join("mcp_entry.json"),
            serde_json::to_string_pretty(&removed_entry).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        fs::write(qdir.join("backup_config.json"), &raw).map_err(|e| e.to_string())?;
        fs::write(
            &cfg_path,
            serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;

        let entry = QuarantineEntry {
            id: qid,
            asset_id: asset_id.to_string(),
            name: name.to_string(),
            kind: AssetKind::McpServer,
            host_agent: "claude-desktop".to_string(),
            original_path: cfg_path.to_string_lossy().into_owned(),
            quarantined_at: Utc::now().to_rfc3339(),
        };
        fs::write(
            qdir.join("meta.json"),
            serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        return Ok(entry);
    }

    let (host, name, src_dir) = resolve_skill_dir(asset_id)?;
    let payload_dir = qdir.join("payload");
    move_dir(&src_dir, &payload_dir)?;

    let entry = QuarantineEntry {
        id: qid,
        asset_id: asset_id.to_string(),
        name,
        kind: AssetKind::Skill,
        host_agent: host,
        original_path: src_dir.to_string_lossy().into_owned(),
        quarantined_at: Utc::now().to_rfc3339(),
    };
    fs::write(
        qdir.join("meta.json"),
        serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(entry)
}

pub fn list_quarantined() -> Vec<QuarantineEntry> {
    let mut out = Vec::new();
    let entries = match fs::read_dir(quarantine_root()) {
        Ok(e) => e,
        Err(_) => return out,
    };
    for dir in entries.flatten() {
        let meta_path = dir.path().join("meta.json");
        if let Ok(raw) = fs::read_to_string(meta_path) {
            if let Ok(item) = serde_json::from_str::<QuarantineEntry>(&raw) {
                out.push(item);
            }
        }
    }
    out.sort_by(|a, b| b.quarantined_at.cmp(&a.quarantined_at));
    out
}

pub fn restore_quarantined(quarantine_id: &str) -> Result<String, String> {
    if !is_safe_segment(quarantine_id) {
        return Err("invalid_quarantine_id".to_string());
    }
    let qdir = quarantine_root().join(quarantine_id);
    let raw = fs::read_to_string(qdir.join("meta.json")).map_err(|e| e.to_string())?;
    let entry: QuarantineEntry = serde_json::from_str(&raw).map_err(|e| e.to_string())?;

    if entry.kind == AssetKind::McpServer {
        let cfg_path = PathBuf::from(&entry.original_path);
        let entry_raw =
            fs::read_to_string(qdir.join("mcp_entry.json")).map_err(|e| e.to_string())?;
        let mcp_val: Value = serde_json::from_str(&entry_raw).map_err(|e| e.to_string())?;
        let cfg_raw = fs::read_to_string(&cfg_path).map_err(|e| e.to_string())?;
        let mut root: Value = serde_json::from_str(&cfg_raw).map_err(|e| e.to_string())?;
        if let Some(obj) = root.get_mut("mcpServers").and_then(|m| m.as_object_mut()) {
            obj.insert(entry.name.clone(), mcp_val);
        }
        fs::write(
            &cfg_path,
            serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let _ = fs::remove_dir_all(&qdir);
        return Ok(entry.original_path);
    }

    let dest = PathBuf::from(&entry.original_path);
    if dest.exists() {
        return Err("restore_target_already_exists".to_string());
    }
    move_dir(&qdir.join("payload"), &dest)?;
    let _ = fs::remove_dir_all(&qdir);
    Ok(entry.original_path)
}

/// Permanently delete an active skill or MCP entry (strictly verified inside AI roots).
pub fn delete_asset_permanently(asset_id: &str) -> Result<bool, String> {
    let parts: Vec<&str> = asset_id.splitn(3, ':').collect();
    if parts.len() == 3 && parts[0] == "claude-desktop" && parts[1] == "mcp" {
        let q = quarantine_asset(asset_id)?;
        return delete_quarantined_permanently(&q.id);
    }
    let (_host, _name, target) = resolve_skill_dir(asset_id)?;
    fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Permanently remove a quarantined item from disk.
pub fn delete_quarantined_permanently(quarantine_id: &str) -> Result<bool, String> {
    if !is_safe_segment(quarantine_id) {
        return Err("invalid_quarantine_id".to_string());
    }
    let qdir = quarantine_root().join(quarantine_id);
    if !qdir.is_dir() {
        return Err("quarantine_entry_not_found".to_string());
    }
    fs::remove_dir_all(&qdir).map_err(|e| e.to_string())?;
    Ok(true)
}
