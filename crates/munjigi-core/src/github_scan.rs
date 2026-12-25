use crate::scanner::scan_directory;
use crate::types::{
    ActionLevel, AssetDetail, AssetKind, AssetSummary, Capability, CapabilityKind, Confidence,
    Finding, RuleLane, Severity,
};
use chrono::Utc;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use ulid::Ulid;
use zip::ZipArchive;

const MAX_ZIP_DOWNLOAD_BYTES: u64 = 15 * 1024 * 1024;
const MAX_UNCOMPRESSED_BYTES: u64 = 25 * 1024 * 1024;
const MAX_EXTRACTED_FILES: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubTarget {
    pub owner: String,
    pub repo: String,
    pub branch: Option<String>,
    pub subpath: Option<String>,
}

/// Parse `https://github.com/<owner>/<repo>` or `https://github.com/<owner>/<repo>/tree/<branch>/<subpath>`.
pub fn parse_github_target(raw: &str) -> Result<GitHubTarget, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    let rest = trimmed
        .strip_prefix("https://github.com/")
        .ok_or_else(|| "invalid_github_url: must start with https://github.com/".to_string())?;
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.len() < 2 {
        return Err("invalid_github_url: expected owner/repo".to_string());
    }
    let owner = parts[0];
    let repo = parts[1].trim_end_matches(".git");
    let valid_seg = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s != "."
            && s != ".."
            && !s.contains("..")
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !valid_seg(owner) || !valid_seg(repo) {
        return Err("invalid_github_url: illegal characters in owner or repo".to_string());
    }

    let (branch, subpath) = if parts.len() >= 4 && (parts[2] == "tree" || parts[2] == "blob") {
        let br = parts[3];
        if !valid_seg(br) {
            return Err("invalid_github_url: illegal branch name".to_string());
        }
        let sub = if parts.len() > 4 {
            let joined = parts[4..].join("/");
            if joined.contains("..") {
                return Err("invalid_github_url: path traversal in subpath".to_string());
            }
            Some(joined)
        } else {
            None
        };
        (Some(br.to_string()), sub)
    } else {
        (None, None)
    };

    Ok(GitHubTarget {
        owner: owner.to_string(),
        repo: repo.to_string(),
        branch,
        subpath,
    })
}

/// Backward-compatible wrapper returning `(owner, repo)`.
pub fn parse_github_repo_url(raw: &str) -> Result<(String, String), String> {
    let t = parse_github_target(raw)?;
    Ok((t.owner, t.repo))
}

/// Unified pre-install scanner: accepts GitHub URLs (repo or subfolder), `npx`/`uvx` commands, or local folders.
pub fn scan_target_input(raw_input: &str) -> Result<AssetDetail, String> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err("empty_scan_input".to_string());
    }
    if trimmed.starts_with("https://github.com/") {
        return scan_github_repo(trimmed);
    }
    if let Some(pkg) = parse_npx_package(trimmed) {
        return scan_npm_package(&pkg);
    }
    if let Some(pkg) = parse_uvx_package(trimmed) {
        return scan_pypi_package(&pkg);
    }
    let path = PathBuf::from(trimmed);
    if path.is_dir() {
        let res = scan_directory(&path);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "local-folder".to_string());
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
        let mut cap_kinds: Vec<CapabilityKind> = res.capabilities.iter().map(|c| c.kind).collect();
        cap_kinds.dedup();
        return Ok(AssetDetail {
            summary: AssetSummary {
                id: format!("scan:{}", Ulid::new()),
                name,
                kind: AssetKind::Skill,
                host_agent: "manual-scan".to_string(),
                content_hash: res.tree_hash,
                approved_hash: None,
                action_level,
                capabilities: cap_kinds,
                findings_count: res.findings.len() as u32,
                updated_at: Utc::now().to_rfc3339(),
            },
            source_label: trimmed.to_string(),
            capabilities: res.capabilities,
            findings: res.findings,
            parse_warnings: res.parse_warnings,
        });
    }

    Err("unsupported_scan_input: provide a GitHub URL, npx/uvx command, or local folder path".to_string())
}

pub fn parse_npx_package(raw: &str) -> Option<String> {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    let first = tokens.first()?.to_ascii_lowercase();
    if !matches!(first.as_str(), "npx" | "pnpx" | "bunx") {
        return None;
    }
    for tok in tokens.iter().skip(1) {
        if tok.starts_with('-') {
            continue;
        }
        let clean = tok.trim_matches(|c| c == '"' || c == '\'');
        // Strip @version suffix while preserving @scope/name
        let pkg = if let Some(rest) = clean.strip_prefix('@') {
            if let Some((scope_name, _ver)) = rest.rsplit_once('@') {
                format!("@{scope_name}")
            } else {
                clean.to_string()
            }
        } else {
            clean.split('@').next().unwrap_or(clean).to_string()
        };
        if !pkg.is_empty() && !pkg.contains("..") {
            return Some(pkg);
        }
    }
    None
}

pub fn parse_uvx_package(raw: &str) -> Option<String> {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    let first = tokens.first()?.to_ascii_lowercase();
    let start_idx = if first == "uvx" {
        1
    } else if (first == "pip" || first == "pip3") && tokens.get(1).copied() == Some("install") {
        2
    } else {
        return None;
    };
    for tok in tokens.iter().skip(start_idx) {
        if tok.starts_with('-') {
            continue;
        }
        let clean = tok
            .trim_matches(|c| c == '"' || c == '\'')
            .split(&['=', '>', '<', '~', '['][..])
            .next()
            .unwrap_or("");
        if !clean.is_empty() && !clean.contains("..") {
            return Some(clean.to_string());
        }
    }
    None
}

fn scan_npm_package(pkg: &str) -> Result<AssetDetail, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("Munjigi-Security-Scanner/0.3")
        .build();
    let url = format!("https://registry.npmjs.org/{pkg}");
    let json: serde_json::Value = agent
        .get(&url)
        .call()
        .map_err(|e| format!("npm_registry_error: {e}"))?
        .into_json()
        .map_err(|e| format!("npm_json_error: {e}"))?;

    let latest = json
        .get("dist-tags")
        .and_then(|t| t.get("latest"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let ver_obj = json.get("versions").and_then(|v| v.get(latest));

    let mut findings = Vec::new();
    let mut capabilities = vec![Capability {
        kind: CapabilityKind::ShellExec,
        scope: format!("npx {pkg}@{latest}"),
    }];
    let mut warnings = vec!["scope_note: npm_metadata_and_install_scripts_checked".to_string()];

    if let Some(scripts) = ver_obj
        .and_then(|v| v.get("scripts"))
        .and_then(|s| s.as_object())
    {
        for hook_name in ["preinstall", "install", "postinstall"] {
            if let Some(cmd) = scripts.get(hook_name).and_then(|v| v.as_str()) {
                let mut params = BTreeMap::new();
                params.insert("file".to_string(), format!("{pkg}/package.json"));
                params.insert("script".to_string(), hook_name.to_string());
                findings.push(Finding {
                    id: Ulid::new().to_string(),
                    rule_id: "MJG-PKG-001".to_string(),
                    lane: RuleLane::Hunt,
                    severity: Severity::High,
                    confidence: Confidence::High,
                    action_level: ActionLevel::NeedsReview,
                    params,
                    excerpt: format!("{hook_name}: {cmd}"),
                    excerpt_truncated: false,
                    relative_path: Some("package.json".to_string()),
                    line: None,
                });
            }
        }
    }

    if let Some(repo_url) = json
        .get("repository")
        .and_then(|r| r.get("url"))
        .and_then(|u| u.as_str())
    {
        warnings.push(format!("repository: {repo_url}"));
    } else {
        warnings.push("missing_source_repository_url".to_string());
    }

    let action_level = if !findings.is_empty() {
        ActionLevel::NeedsReview
    } else {
        ActionLevel::Info
    };
    let shasum = ver_obj
        .and_then(|v| v.get("dist"))
        .and_then(|d| d.get("shasum"))
        .and_then(|s| s.as_str())
        .unwrap_or("npm-registry")
        .to_string();

    Ok(AssetDetail {
        summary: AssetSummary {
            id: format!("npm:{pkg}@{latest}"),
            name: format!("{pkg}@{latest}"),
            kind: AssetKind::McpServer,
            host_agent: "npm-precheck".to_string(),
            content_hash: shasum,
            approved_hash: None,
            action_level,
            capabilities: vec![CapabilityKind::ShellExec],
            findings_count: findings.len() as u32,
            updated_at: Utc::now().to_rfc3339(),
        },
        source_label: format!("https://www.npmjs.com/package/{pkg} (v{latest})"),
        capabilities: std::mem::take(&mut capabilities),
        findings,
        parse_warnings: warnings,
    })
}

fn scan_pypi_package(pkg: &str) -> Result<AssetDetail, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("Munjigi-Security-Scanner/0.3")
        .build();
    let url = format!("https://pypi.org/pypi/{pkg}/json");
    let json: serde_json::Value = agent
        .get(&url)
        .call()
        .map_err(|e| format!("pypi_registry_error: {e}"))?
        .into_json()
        .map_err(|e| format!("pypi_json_error: {e}"))?;

    let version = json
        .get("info")
        .and_then(|i| i.get("version"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let digest = json
        .get("urls")
        .and_then(|u| u.as_array())
        .and_then(|arr| arr.first())
        .and_then(|f| f.get("digests"))
        .and_then(|d| d.get("sha256"))
        .and_then(|s| s.as_str())
        .unwrap_or("pypi-registry")
        .to_string();

    let warnings = vec!["scope_note: pypi_metadata_checked_without_execution".to_string()];

    Ok(AssetDetail {
        summary: AssetSummary {
            id: format!("pypi:{pkg}@{version}"),
            name: format!("{pkg}@{version}"),
            kind: AssetKind::McpServer,
            host_agent: "pypi-precheck".to_string(),
            content_hash: digest,
            approved_hash: None,
            action_level: ActionLevel::Info,
            capabilities: vec![CapabilityKind::ShellExec],
            findings_count: 0,
            updated_at: Utc::now().to_rfc3339(),
        },
        source_label: format!("https://pypi.org/project/{pkg}/{version}/"),
        capabilities: vec![Capability {
            kind: CapabilityKind::ShellExec,
            scope: format!("uvx {pkg}=={version}"),
        }],
        findings: Vec::new(),
        parse_warnings: warnings,
    })
}

/// Download a public GitHub repository archive ZIP without executing anything,
/// extract into an isolated temp folder with zip-bomb/symlink guards, and run static analysis.
pub fn scan_github_repo(url: &str) -> Result<AssetDetail, String> {
    let target = parse_github_target(url)?;
    let (owner, repo) = (&target.owner, &target.repo);
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Munjigi-Security-Scanner/0.3")
        .build();

    let branch = if let Some(b) = target.branch.clone() {
        b
    } else {
        let repo_api = format!("https://api.github.com/repos/{owner}/{repo}");
        let repo_json: serde_json::Value = agent
            .get(&repo_api)
            .call()
            .map_err(|e| format!("github_api_error: {e}"))?
            .into_json()
            .map_err(|e| format!("github_json_error: {e}"))?;
        repo_json
            .get("default_branch")
            .and_then(|v| v.as_str())
            .unwrap_or("main")
            .to_string()
    };

    let commit_api = format!("https://api.github.com/repos/{owner}/{repo}/commits/{branch}");
    let commit_sha = agent
        .get(&commit_api)
        .call()
        .ok()
        .and_then(|r| r.into_json::<serde_json::Value>().ok())
        .and_then(|j| j.get("sha").and_then(|s| s.as_str()).map(String::from))
        .unwrap_or_else(|| branch.clone());

    let zip_url = format!("https://codeload.github.com/{owner}/{repo}/zip/{commit_sha}");
    let resp = agent
        .get(&zip_url)
        .call()
        .map_err(|e| format!("github_zip_download_failed: {e}"))?;

    let mut zip_bytes = Vec::new();
    resp.into_reader()
        .take(MAX_ZIP_DOWNLOAD_BYTES + 1)
        .read_to_end(&mut zip_bytes)
        .map_err(|e| format!("zip_read_error: {e}"))?;
    if zip_bytes.len() as u64 > MAX_ZIP_DOWNLOAD_BYTES {
        return Err("zip_exceeds_size_limit".to_string());
    }

    let temp_dir = std::env::temp_dir().join(format!("munjigi_gh_{}", Ulid::new()));
    fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

    let result = (|| -> Result<AssetDetail, String> {
        let mut archive =
            ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("invalid_zip: {e}"))?;
        let mut total_uncompressed = 0u64;
        let mut extracted_files = 0usize;
        let mut extra_warnings = vec!["scope_note: dependencies_not_scanned".to_string()];
        let mut root_folder_name: Option<String> = None;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            if file.is_dir() {
                continue;
            }
            extracted_files += 1;
            if extracted_files > MAX_EXTRACTED_FILES {
                extra_warnings.push("archive_truncated: max_file_count_reached".to_string());
                break;
            }
            let Some(enclosed) = file.enclosed_name().map(PathBuf::from) else {
                extra_warnings.push("unsafe_zip_path_skipped".to_string());
                continue;
            };
            if root_folder_name.is_none() {
                root_folder_name = enclosed
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned());
            }
            total_uncompressed = total_uncompressed.saturating_add(file.size());
            if total_uncompressed > MAX_UNCOMPRESSED_BYTES {
                return Err("uncompressed_zip_exceeds_limit".to_string());
            }
            let out_path = temp_dir.join(&enclosed);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut buf = Vec::new();
            file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            if enclosed
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n == ".gitattributes")
                .unwrap_or(false)
            {
                if let Ok(text) = std::str::from_utf8(&buf) {
                    if text.contains("export-ignore") {
                        extra_warnings.push(
                            "gitattributes_export_ignore_detected: zip_may_differ_from_clone"
                                .to_string(),
                        );
                    }
                    if text.contains("filter=lfs") {
                        extra_warnings.push("git_lfs_pointers_detected".to_string());
                    }
                }
            }
            fs::write(&out_path, buf).map_err(|e| e.to_string())?;
        }

        let scan_root = match (&root_folder_name, &target.subpath) {
            (Some(root_name), Some(sub)) => {
                let candidate = temp_dir.join(root_name).join(sub);
                if candidate.is_dir() {
                    candidate
                } else {
                    extra_warnings.push(format!("subpath_not_found_scanned_root: {sub}"));
                    temp_dir.clone()
                }
            }
            _ => temp_dir.clone(),
        };

        let mut scan = scan_directory(&scan_root);
        scan.parse_warnings.extend(extra_warnings);

        let action_level = if scan
            .findings
            .iter()
            .any(|f| f.action_level == ActionLevel::Blocked)
        {
            ActionLevel::Blocked
        } else if !scan.findings.is_empty()
            || scan
                .parse_warnings
                .iter()
                .any(|w| !w.starts_with("scope_note:"))
        {
            ActionLevel::NeedsReview
        } else {
            ActionLevel::Info
        };
        let mut cap_kinds: Vec<CapabilityKind> = scan.capabilities.iter().map(|c| c.kind).collect();
        cap_kinds.dedup();
        let short_sha = &commit_sha[..commit_sha.len().min(10)];
        let display_name = match &target.subpath {
            Some(sub) => format!("{owner}/{repo}/{sub}"),
            None => format!("{owner}/{repo}"),
        };

        Ok(AssetDetail {
            summary: AssetSummary {
                id: format!("github:{display_name}@{short_sha}"),
                name: display_name,
                kind: AssetKind::Skill,
                host_agent: "github-precheck".to_string(),
                content_hash: scan.tree_hash,
                approved_hash: None,
                action_level,
                capabilities: cap_kinds,
                findings_count: scan.findings.len() as u32,
                updated_at: Utc::now().to_rfc3339(),
            },
            source_label: format!("https://github.com/{owner}/{repo} @ {short_sha}"),
            capabilities: scan.capabilities,
            findings: scan.findings,
            parse_warnings: scan.parse_warnings,
        })
    })();

    let _ = fs::remove_dir_all(&temp_dir);
    result
}
