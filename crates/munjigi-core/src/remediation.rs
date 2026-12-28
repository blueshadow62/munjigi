use crate::hooks::munjigi_data_dir;
use crate::scanner::redact_secrets;
use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExposedSecret {
    pub id: String,
    pub file_path: String,
    pub line: u32,
    pub secret_kind: String,
    pub masked_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactionResult {
    pub file_path: String,
    pub backup_path: String,
    pub redacted_count: u32,
}

fn approved_hashes_path() -> PathBuf {
    munjigi_data_dir().join("approved_hashes.json")
}

pub(crate) static APPROVAL_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn read_approvals() -> Result<BTreeMap<String, String>, String> {
    match fs::read_to_string(approved_hashes_path()) {
        Ok(body) => serde_json::from_str(&body).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn load_approved_hashes() -> BTreeMap<String, String> {
    read_approvals().unwrap_or_default()
}

pub fn approve_asset_hash(asset_id: &str, content_hash: &str) -> Result<(), String> {
    let _guard = APPROVAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = read_approvals()?;
    map.insert(asset_id.to_string(), content_hash.to_string());
    save_approvals(&map)
}

pub(crate) fn save_approvals(map: &BTreeMap<String, String>) -> Result<(), String> {
    let dir = munjigi_data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("approved_hashes.tmp");
    let body = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, approved_hashes_path()).map_err(|e| e.to_string())?;
    Ok(())
}

fn secret_patterns() -> &'static Vec<(&'static str, Regex)> {
    static PATS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATS.get_or_init(|| {
        vec![
            (
                "OpenAI / Anthropic API Key",
                Regex::new(r"sk-[A-Za-z0-9_-]{20,}").unwrap(),
            ),
            (
                "GitHub Personal Access Token",
                Regex::new(r"(?:ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})").unwrap(),
            ),
            (
                "AWS Access Key ID",
                Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(),
            ),
            (
                "Google API Key",
                Regex::new(r"AIza[0-9A-Za-z_-]{25,}").unwrap(),
            ),
            (
                "Slack Token",
                Regex::new(r"xox[baprs]-[0-9A-Za-z-]{10,}").unwrap(),
            ),
        ]
    })
}

fn candidate_config_files() -> Vec<PathBuf> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let mut files = vec![
        home.join(".claude").join("settings.json"),
        home.join(".claude.json"),
        home.join(".codex").join("config.toml"),
        home.join(".cursor").join("mcp.json"),
        home.join(".gemini").join("settings.json"),
    ];
    #[cfg(target_os = "windows")]
    if let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) {
        files.push(roaming.join("Claude").join("claude_desktop_config.json"));
    }
    #[cfg(target_os = "macos")]
    {
        files.push(
            home.join("Library")
                .join("Application Support")
                .join("Claude")
                .join("claude_desktop_config.json"),
        );
    }
    files
}

/// Scan local AI agent config files for plaintext API keys (never returns raw key values).
pub fn scan_exposed_secrets() -> Vec<ExposedSecret> {
    let mut found = Vec::new();
    for path in candidate_config_files() {
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let path_str = path.to_string_lossy().into_owned();
        for (idx, line) in content.lines().enumerate() {
            for (kind, re) in secret_patterns() {
                if re.is_match(line) {
                    found.push(ExposedSecret {
                        id: format!("{}:{}", path_str, idx + 1),
                        file_path: path_str.clone(),
                        line: (idx + 1) as u32,
                        secret_kind: (*kind).to_string(),
                        masked_preview: redact_secrets(line.trim()).chars().take(120).collect(),
                    });
                    break;
                }
            }
        }
    }
    found
}

/// 5-step safe redaction: verifies path is an AI config file, creates timestamped backup,
/// replaces plaintext keys with `[REDACTED_BY_MUNJIGI]`, and writes atomically.
pub fn redact_secrets_in_config(file_path: &str) -> Result<RedactionResult, String> {
    let target = Path::new(file_path);
    let allowed = candidate_config_files();
    let canon_target = fs::canonicalize(target).map_err(|e| e.to_string())?;
    let is_allowed = allowed
        .iter()
        .filter_map(|p| fs::canonicalize(p).ok())
        .any(|p| p == canon_target);
    if !is_allowed {
        return Err("path_not_in_allowed_ai_configs".to_string());
    }

    let raw = fs::read_to_string(&canon_target).map_err(|e| e.to_string())?;
    let backup_dir = munjigi_data_dir().join("backups");
    fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    let ts = Utc::now().format("%Y%m%dT%H%M%SZ");
    let fname = canon_target
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let backup_path = backup_dir.join(format!("secret_backup_{fname}_{ts}"));
    fs::write(&backup_path, &raw).map_err(|e| e.to_string())?;

    let mut redacted = raw.clone();
    let mut count = 0u32;
    for (_kind, re) in secret_patterns() {
        let matches = re.find_iter(&redacted).count() as u32;
        if matches > 0 {
            count += matches;
            redacted = re
                .replace_all(&redacted, "[REDACTED_BY_MUNJIGI]")
                .into_owned();
        }
    }

    let tmp_path = canon_target.with_extension("munjigi.tmp");
    fs::write(&tmp_path, redacted).map_err(|e| e.to_string())?;
    fs::rename(&tmp_path, &canon_target).map_err(|e| e.to_string())?;
    Ok(RedactionResult {
        file_path: canon_target.to_string_lossy().into_owned(),
        backup_path: backup_path.to_string_lossy().into_owned(),
        redacted_count: count,
    })
}
