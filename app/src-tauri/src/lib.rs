use chrono::{DateTime, Utc};
use munjigi_core::ai_analyzer::{deep_analyze_with_ai as run_deep_analyze, detect_ai_analyzers};
use munjigi_core::ai_analyzer::{chat_with_ai as run_chat, ChatMessage, ChatReply};
use munjigi_core::atr_engine::atr_rule_count;
use munjigi_core::github_scan::{scan_github_repo, scan_target_input as run_scan_target_input};
use munjigi_core::hook_eval::{evaluate_hook, is_policy_paused};
use munjigi_core::hooks::{
    install_antigravity_hook, uninstall_antigravity_hook,
    install_claude_code_hook, install_cursor_hook, munjigi_data_dir, uninstall_claude_code_hook,
    uninstall_cursor_hook, SpoolEvent,
};
use munjigi_core::inventory::{discover_inventory_index, get_asset_detail, InventoryIndex};
use munjigi_core::posture::collect_pc_posture;
use munjigi_core::quarantine::{
    delete_asset_permanently as run_delete_asset,
    delete_quarantined_permanently as run_delete_quarantined,
    list_quarantined as run_list_quarantined, quarantine_asset as run_quarantine_asset,
    restore_quarantined as run_restore_quarantined,
};
use munjigi_core::remediation::{
    approve_asset_hash as run_approve_asset_hash,
    redact_secrets_in_config as run_redact_secrets, scan_exposed_secrets as run_scan_secrets,
    ExposedSecret, RedactionResult,
};
use munjigi_core::scanner::scan_directory;
use munjigi_core::{
    ActionLevel, AiAnalyzerInfo, AssetDetail, AssetSummary, Confidence, DeepAnalysisResult,
    Finding, HookAction, HookDecision, IncidentDetail, IncidentKind, IncidentResolution,
    IncidentSummary, Overview, PolicySnapshot, ProtectionStatus, QuarantineEntry, RuleLane,
    Severity, UpdateCheckResult, CONTRACT_VERSION,
};
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use std::path::PathBuf;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WindowEvent, Wry};

/// Held in app state so the tray icon and its menu live as long as the app.
struct TrayHandle(#[allow(dead_code)] TrayIcon<Wry>);

/// Tray and single-instance callbacks run inside a native window procedure. Changing the
/// window from there re-enters WebView2 and can hang the main thread, so the work is queued
/// from another thread and runs after the callback returns.
fn show_main_window(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
        }
    });
}

fn load_policy() -> PolicySnapshot {
    let path = munjigi_data_dir().join("policy_snapshot.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_policy_atomic(policy: &PolicySnapshot) -> Result<(), String> {
    let dir = munjigi_data_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("policy_snapshot.tmp");
    let final_path = dir.join("policy_snapshot.json");
    let body = serde_json::to_string_pretty(policy).map_err(|e| e.to_string())?;
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &final_path).map_err(|e| e.to_string())?;
    Ok(())
}

fn read_spool_incidents() -> Vec<IncidentDetail> {
    let dir = munjigi_data_dir().join("event_spool");
    let mut out = Vec::new();
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    for entry in entries.flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(ev) = serde_json::from_str::<SpoolEvent>(&raw) else {
            continue;
        };
        if ev.decision.action == HookAction::Allow {
            continue;
        }
        let action_level = match ev.decision.action {
            HookAction::Deny => ActionLevel::Blocked,
            HookAction::Ask => ActionLevel::NeedsReview,
            HookAction::Allow => ActionLevel::Info,
        };
        let rule_id = ev
            .decision
            .rule_id
            .clone()
            .unwrap_or_else(|| "MJG-HOOK-001".to_string());
        let summary = IncidentSummary {
            id: ev.id.clone(),
            kind: if ev.decision.action == HookAction::Deny {
                IncidentKind::HookBlocked
            } else {
                IncidentKind::HookAsk
            },
            action_level,
            title_rule_id: rule_id.clone(),
            params: ev.decision.params.clone(),
            asset_id: None,
            content_hash: ev.id.clone(),
            created_at: ev.timestamp.clone(),
            resolved: ev.resolved,
        };
        let finding = Finding {
            id: format!("f_{}", ev.id),
            rule_id,
            lane: RuleLane::Enforce,
            severity: Severity::High,
            confidence: Confidence::High,
            action_level,
            params: ev.decision.params.clone(),
            excerpt: format!("{} ({})", ev.tool_name, ev.host_agent),
            excerpt_truncated: false,
            relative_path: None,
            line: None,
        };
        out.push(IncidentDetail {
            summary,
            findings: vec![finding],
            semantic_diff: Vec::new(),
            raw_diff_preview: None,
            raw_diff_truncated: false,
        });
    }
    out.sort_by(|a, b| b.summary.created_at.cmp(&a.summary.created_at));
    out
}

struct Snapshot {
    created: Instant,
    index: InventoryIndex,
    assets: OnceLock<Vec<AssetSummary>>,
}

impl Snapshot {
    fn assets(&self) -> &[AssetSummary] {
        self.assets.get_or_init(|| self.index.scan())
    }
}

type Slot = OnceLock<Arc<Snapshot>>;
static INVENTORY: Mutex<Option<Arc<Slot>>> = Mutex::new(None);

fn cached_inventory() -> Arc<Snapshot> {
    // Share in-flight work without holding the mutex during disk I/O.
    let slot = {
        let mut cache = INVENTORY.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(snapshot) = cache.as_ref().and_then(|slot| slot.get()) {
            if snapshot.created.elapsed() >= Duration::from_secs(60) {
                *cache = None;
            }
        }
        cache.get_or_insert_with(Default::default).clone()
    };
    slot.get_or_init(|| {
        Arc::new(Snapshot {
            index: discover_inventory_index(),
            created: Instant::now(),
            assets: OnceLock::new(),
        })
    })
    .clone()
}

// Detach the old snapshot even on early returns after a partial mutation.
struct InvalidateInventoryOnDrop;

impl Drop for InvalidateInventoryOnDrop {
    fn drop(&mut self) {
        *INVENTORY.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[tauri::command]
async fn get_overview() -> Result<Overview, String> {
    tauri::async_runtime::spawn_blocking(build_overview)
        .await
        .map_err(|e| e.to_string())
}

fn build_overview() -> Overview {
    let snapshot = cached_inventory();
    let agents = snapshot.index.agents.clone();
    let total_assets_count = snapshot.index.asset_count();
    if snapshot.assets.get().is_none() {
        tauri::async_runtime::spawn_blocking(move || {
            snapshot.assets();
        });
    }
    let incidents = read_spool_incidents();
    let policy = load_policy();
    let any_hook = agents.iter().any(|a| a.hook_installed);
    let status = if is_policy_paused(&policy) {
        ProtectionStatus::Paused
    } else if any_hook {
        ProtectionStatus::Protected
    } else {
        ProtectionStatus::Degraded
    };
    let today = Utc::now().date_naive();
    let pending_count = incidents.iter().filter(|i| !i.summary.resolved).count() as u32;
    let blocked_count = incidents
        .iter()
        .filter(|i| {
            i.summary.action_level == ActionLevel::Blocked
                && DateTime::parse_from_rfc3339(&i.summary.created_at)
                    .map(|dt| dt.with_timezone(&Utc).date_naive() == today)
                    .unwrap_or(false)
        })
        .count() as u32;

    Overview {
        contract_version: CONTRACT_VERSION,
        status,
        last_health_check_at: Some(Utc::now().to_rfc3339()),
        pending_incidents_count: pending_count,
        blocked_today_count: blocked_count,
        total_assets_count,
        prompts_per_1k_calls: 0.0,
        agents,
    }
}

#[tauri::command]
async fn list_assets() -> Result<Vec<AssetSummary>, String> {
    tauri::async_runtime::spawn_blocking(|| cached_inventory().assets().to_vec())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_asset(id: String) -> Result<AssetDetail, String> {
    tauri::async_runtime::spawn_blocking(move || get_asset_detail(&id))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "asset_not_found".to_string())
}

#[tauri::command]
async fn scan_local_folder(path: String) -> Result<AssetDetail, String> {
    tauri::async_runtime::spawn_blocking(move || scan_folder(path))
        .await
        .map_err(|e| e.to_string())?
}

fn scan_folder(path: String) -> Result<AssetDetail, String> {
    let p = PathBuf::from(&path);
    if !p.is_dir() {
        return Err("target_not_directory".to_string());
    }
    let res = scan_directory(&p);
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "scanned-folder".to_string());
    let action_level = if res
        .findings
        .iter()
        .any(|f| f.action_level == ActionLevel::Blocked)
    {
        ActionLevel::Blocked
    } else if !res.findings.is_empty() || !res.parse_warnings.is_empty() {
        ActionLevel::NeedsReview
    } else {
        ActionLevel::Info
    };
    let mut cap_kinds: Vec<_> = res.capabilities.iter().map(|c| c.kind).collect();
    cap_kinds.dedup();
    Ok(AssetDetail {
        summary: AssetSummary {
            id: format!("scan:{}", ulid::Ulid::new()),
            name,
            kind: munjigi_core::AssetKind::Skill,
            host_agent: "manual-scan".to_string(),
            content_hash: res.tree_hash,
            approved_hash: None,
            action_level,
            capabilities: cap_kinds,
            findings_count: res.findings.len() as u32,
            updated_at: Utc::now().to_rfc3339(),
        },
        source_label: path,
        capabilities: res.capabilities,
        findings: res.findings,
        parse_warnings: res.parse_warnings,
    })
}

#[tauri::command(async)]
fn list_incidents() -> Vec<IncidentSummary> {
    read_spool_incidents()
        .into_iter()
        .map(|d| d.summary)
        .collect()
}

#[tauri::command(async)]
fn get_incident(id: String) -> Result<IncidentDetail, String> {
    read_spool_incidents()
        .into_iter()
        .find(|d| d.summary.id == id)
        .ok_or_else(|| "incident_not_found".to_string())
}

#[tauri::command]
fn resolve_incident(
    id: String,
    content_hash: String,
    resolution: IncidentResolution,
) -> Result<(), String> {
    let path = munjigi_data_dir().join("event_spool").join(format!("{id}.json"));
    if !path.exists() {
        return Err("StaleTarget".to_string());
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut ev: SpoolEvent = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if ev.id != content_hash {
        return Err("StaleTarget".to_string());
    }
    if resolution == IncidentResolution::AllowThisVersion {
        let mut policy = load_policy();
        if !policy.allowed_hashes.contains(&content_hash) {
            policy.allowed_hashes.push(content_hash);
            policy.updated_at = Utc::now().to_rfc3339();
            save_policy_atomic(&policy)?;
        }
    }
    ev.resolved = true;
    ev.resolution = Some(resolution);
    let updated = serde_json::to_string_pretty(&ev).map_err(|e| e.to_string())?;
    fs::write(&path, updated).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn test_hook_rule(tool_name: String, tool_input: String) -> HookDecision {
    let policy = load_policy();
    evaluate_hook(&tool_name, &tool_input, Some(&policy))
}

#[tauri::command]
fn get_policy() -> PolicySnapshot {
    load_policy()
}

#[tauri::command]
fn set_policy(mut policy: PolicySnapshot) -> Result<PolicySnapshot, String> {
    policy.contract_version = CONTRACT_VERSION;
    policy.updated_at = Utc::now().to_rfc3339();
    save_policy_atomic(&policy)?;
    Ok(policy)
}

#[tauri::command]
async fn scan_github(url: String) -> Result<AssetDetail, String> {
    tauri::async_runtime::spawn_blocking(move || scan_github_repo(&url))
        .await
        .map_err(|e| format!("task_join_error: {e}"))?
}

#[tauri::command]
async fn scan_target_input(input: String) -> Result<AssetDetail, String> {
    tauri::async_runtime::spawn_blocking(move || run_scan_target_input(&input))
        .await
        .map_err(|e| format!("task_join_error: {e}"))?
}

#[tauri::command]
async fn list_ai_analyzers() -> Vec<AiAnalyzerInfo> {
    tauri::async_runtime::spawn_blocking(detect_ai_analyzers)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn deep_analyze_with_ai(
    analyzer_id: String,
    asset_name: String,
    summary_text: String,
    locale: String,
) -> Result<DeepAnalysisResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        run_deep_analyze(&analyzer_id, &asset_name, &summary_text, &locale)
    })
    .await
    .map_err(|e| format!("task_join_error: {e}"))?
}

#[tauri::command]
async fn chat_with_ai(
    analyzer_id: String,
    message: String,
    context_summary: Option<String>,
    history: Vec<ChatMessage>,
    locale: String,
) -> Result<ChatReply, String> {
    tauri::async_runtime::spawn_blocking(move || {
        run_chat(&analyzer_id, &message, context_summary.as_deref(), &history, &locale)
    })
    .await
    .map_err(|e| format!("task_join_error: {e}"))?
}

const RELEASE_URL: &str = "https://github.com/blueshadow62/munjigi/releases/latest";

fn version_tuple(version: &str) -> Result<(u64, u64, u64), String> {
    let invalid = || format!("Invalid release version: {version}");
    let mut parts = version.split('.');
    let mut next = || {
        let part = parts.next().ok_or_else(invalid)?;
        if part.starts_with('+') || (part.len() > 1 && part.starts_with('0')) {
            return Err(invalid());
        }
        part.parse::<u64>().map_err(|_| invalid())
    };
    let tuple = (next()?, next()?, next()?);
    if parts.next().is_some() {
        return Err(invalid());
    }
    Ok(tuple)
}

#[test]
fn compares_release_versions_numerically() {
    assert!(version_tuple("1.10.0").unwrap() > version_tuple("1.9.99").unwrap());
    assert!(version_tuple("1.2.10").unwrap() > version_tuple("1.2.9").unwrap());
    assert!(version_tuple("1.2").is_err());
    assert!(version_tuple("1.2.3.4").is_err());
}

#[tauri::command]
async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }

    tauri::async_runtime::spawn_blocking(|| {
        let release: Release = ureq::get("https://api.github.com/repos/blueshadow62/munjigi/releases/latest")
            .timeout(Duration::from_secs(10))
            .set("User-Agent", "Munjigi-Updater/1.2")
            .call()
            .map_err(|e| e.to_string())?
            .into_json()
            .map_err(|e| e.to_string())?;
        let current = env!("CARGO_PKG_VERSION");
        let latest = release.tag_name.strip_prefix('v').unwrap_or(&release.tag_name);
        Ok(UpdateCheckResult {
            current_version: current.into(),
            latest_version: latest.into(),
            update_available: version_tuple(latest)? > version_tuple(current)?,
            release_url: RELEASE_URL.into(),
            checked_at: chrono::Utc::now().to_rfc3339(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

const TRUSTED_URLS: &[&str] = &[
    RELEASE_URL,
    "https://github.com/blueshadow62/munjigi/releases",
    "https://code.claude.com/docs/en/overview",
    "https://claude.ai/login",
    "https://github.com/openai/codex",
    "https://chatgpt.com/",
    "https://antigravity.google/",
];

#[tauri::command]
fn open_trusted_url(url: String) -> Result<(), String> {
    if !TRUSTED_URLS.contains(&url.as_str()) {
        return Err("untrusted_url".into());
    }
    #[cfg(target_os = "windows")]
    let opener = "explorer.exe";
    #[cfg(target_os = "macos")]
    let opener = "/usr/bin/open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let opener = "xdg-open";
    std::process::Command::new(opener)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn rejects_untrusted_urls() {
    for url in [
        "https://chatgpt.com", "https://chatgpt.com/?next=example.com",
        "https://antigravity.google.evil.example/", "file:///tmp/file",
        "javascript:alert(1)", " https://claude.ai/login", "https://github.com/openai/codex#",
    ] {
        assert_eq!(open_trusted_url(url.into()), Err("untrusted_url".into()));
    }
}

/// Fixed (program or URI, parameters) pairs per posture check, tried in order.
#[cfg(any(windows, test))]
fn security_settings_targets(check: &str) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match check {
        "defender" => &[("windowsdefender://threatsettings", ""), ("ms-settings:windowsdefender", "")],
        "firewall" => &[("windowsdefender://network", ""), ("ms-settings:windowsdefender", "")],
        "smartscreen" => &[("windowsdefender://appbrowser", ""), ("ms-settings:windowsdefender", "")],
        "windows_update" => &[("ms-settings:windowsupdate", "")],
        "disk_encryption" => &[
            ("ms-settings:deviceencryption", ""),
            ("control.exe", "/name Microsoft.BitLockerDriveEncryption"),
        ],
        _ => return None,
    })
}

#[cfg(target_os = "windows")]
fn shell_open(file: &str, params: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    // A bare program name would be searched for outside System32 first.
    let file = if file == "control.exe" {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
            .join("System32")
            .join(file)
            .into_os_string()
    } else {
        file.into()
    };
    let file = wide(&file);
    let params = wide(params.as_ref());
    const SW_SHOWNORMAL: i32 = 1;
    // SAFETY: both strings are NUL-terminated and outlive the call; other pointers are null.
    let result = unsafe {
        ShellExecuteW(0, std::ptr::null(), file.as_ptr(), params.as_ptr(), std::ptr::null(), SW_SHOWNORMAL)
    };
    result > 32
}

#[tauri::command]
fn open_security_settings(check: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let targets = security_settings_targets(&check).ok_or("unknown_security_check")?;
        if targets.iter().any(|(file, params)| shell_open(file, params)) {
            Ok(())
        } else {
            Err("settings_open_failed".into())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = check;
        Err("unsupported_os".into())
    }
}

#[test]
fn settings_targets_are_limited_to_known_checks() {
    assert_eq!(
        security_settings_targets("windows_update"),
        Some(&[("ms-settings:windowsupdate", "")][..])
    );
    for check in ["", "ms-settings:windowsupdate", "calc.exe", "Defender"] {
        assert_eq!(security_settings_targets(check), None);
    }
}

#[tauri::command]
fn install_agent_hook(agent_id: String, strict_mode: bool) -> Result<String, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| "home_dir_not_found".to_string())?;
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(target_os = "windows")]
    let cli_name = "munjigi-cli.exe";
    #[cfg(not(target_os = "windows"))]
    let cli_name = "munjigi-cli";
    let cli_path = if exe_dir.join(cli_name).exists() {
        exe_dir.join(cli_name)
    } else if exe_dir.join("bin").join(cli_name).exists() {
        exe_dir.join("bin").join(cli_name)
    } else {
        return Err(format!("munjigi_cli_binary_missing: {cli_name}"));
    };

    match agent_id.as_str() {
        "claude-code" => {
            let settings = home.join(".claude").join("settings.json");
            let p = install_claude_code_hook(&settings, &cli_path, strict_mode)?;
            Ok(p.to_string_lossy().into_owned())
        }
        "codex" => {
            let settings = home.join(".codex").join("hooks.json");
            let p = install_claude_code_hook(&settings, &cli_path, strict_mode)?;
            Ok(p.to_string_lossy().into_owned())
        }
        "antigravity-cli" => {
            let settings = home.join(".gemini/config/hooks.json");
            Ok(install_antigravity_hook(&settings, &cli_path)?.to_string_lossy().into_owned())
        }
        "cursor" => {
            let settings = home.join(".cursor").join("hooks.json");
            let p = install_cursor_hook(&settings, &cli_path)?;
            Ok(p.to_string_lossy().into_owned())
        }
        _ => Err(format!("unsupported_agent_hook: {agent_id}")),
    }
}

#[tauri::command]
fn uninstall_agent_hook(agent_id: String) -> Result<bool, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| "home_dir_not_found".to_string())?;
    match agent_id.as_str() {
        "claude-code" => uninstall_claude_code_hook(&home.join(".claude").join("settings.json")),
        "codex" => uninstall_claude_code_hook(&home.join(".codex").join("hooks.json")),
        "antigravity-cli" => uninstall_antigravity_hook(&home.join(".gemini/config/hooks.json")),
        "cursor" => uninstall_cursor_hook(&home.join(".cursor").join("hooks.json")),
        _ => Err(format!("unsupported_agent_hook: {agent_id}")),
    }
}

#[tauri::command]
fn approve_asset_hash(asset_id: String, content_hash: String) -> Result<(), String> {
    let _invalidate = InvalidateInventoryOnDrop;
    run_approve_asset_hash(&asset_id, &content_hash)
}

#[tauri::command(async)]
fn scan_exposed_secrets() -> Vec<ExposedSecret> {
    run_scan_secrets()
}

#[tauri::command]
fn redact_secrets_in_config(file_path: String) -> Result<RedactionResult, String> {
    run_redact_secrets(&file_path)
}

#[tauri::command(async)]
fn get_atr_rule_count() -> usize {
    atr_rule_count()
}

#[tauri::command(async)]
fn get_pc_posture() -> BTreeMap<String, String> {
    collect_pc_posture()
}

#[tauri::command]
async fn promote_skill_to_global(asset_id: String, copy_only: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let _invalidate = InvalidateInventoryOnDrop;
        munjigi_core::quarantine::promote_skill_to_global(&asset_id, copy_only)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn quarantine_asset(asset_id: String) -> Result<QuarantineEntry, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    run_quarantine_asset(&asset_id)
}

#[tauri::command(async)]
fn list_quarantined() -> Vec<QuarantineEntry> {
    run_list_quarantined()
}

#[tauri::command]
fn restore_quarantined(quarantine_id: String) -> Result<String, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    run_restore_quarantined(&quarantine_id)
}

#[tauri::command]
fn delete_asset_permanently(asset_id: String) -> Result<bool, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    run_delete_asset(&asset_id)
}

#[tauri::command]
fn delete_quarantined_permanently(quarantine_id: String) -> Result<bool, String> {
    let _invalidate = InvalidateInventoryOnDrop;
    run_delete_quarantined(&quarantine_id)
}

pub fn run() {
    tauri::Builder::default()
        // Must stay the first plugin: a second launch has to exit before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .setup(|app| {
            let open_item = MenuItem::with_id(app, "open", "문지기 열기", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "종료", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("문지기 · Latchward")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| match event {
                    // React on button release only, because Click fires for press and release.
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                    | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => show_main_window(tray.app_handle()),
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let tray = tray_builder.build(app)?;
            app.manage(TrayHandle(tray));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Keep tray resident when user closes window
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            list_assets,
            get_asset,
            scan_local_folder,
            scan_github,
            scan_target_input,
            list_ai_analyzers,
            deep_analyze_with_ai,
            list_incidents,
            get_incident,
            resolve_incident,
            test_hook_rule,
            get_policy,
            set_policy,
            chat_with_ai,
            check_for_updates,
            open_trusted_url,
            install_agent_hook,
            uninstall_agent_hook,
            promote_skill_to_global,
            quarantine_asset,
            list_quarantined,
            restore_quarantined,
            delete_asset_permanently,
            delete_quarantined_permanently,
            approve_asset_hash,
            scan_exposed_secrets,
            redact_secrets_in_config,
            get_atr_rule_count,
            get_pc_posture,
            open_security_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Munjigi application");
}
