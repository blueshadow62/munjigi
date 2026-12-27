use crate::types::{
    ActionLevel, Capability, CapabilityKind, Confidence, Finding, RuleLane, Severity,
};
use rayon::prelude::*;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use ulid::Ulid;
use walkdir::WalkDir;

const MAX_SCAN_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB per file cap
const MAX_EXCERPT_CHARS: usize = 240;

#[derive(Debug, Clone)]
pub struct DirectoryScanResult {
    pub tree_hash: String,
    pub capabilities: Vec<Capability>,
    pub findings: Vec<Finding>,
    pub parse_warnings: Vec<String>,
    pub scanned_files: u32,
}

/// Redact common API keys / tokens before sending any excerpt to the UI.
pub fn redact_secrets(input: &str) -> String {
    static SECRET_RE: OnceLock<Regex> = OnceLock::new();
    let re = SECRET_RE.get_or_init(|| {
        Regex::new(r"(?i)(sk-[a-z0-9_-]{12,}|ghp_[a-z0-9]{20,}|github_pat_[a-z0-9_]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{25,}|xox[baprs]-[0-9A-Za-z-]{10,})").unwrap()
    });
    re.replace_all(input, "[REDACTED_SECRET]").into_owned()
}

pub fn truncate_excerpt(raw: &str) -> (String, bool) {
    let redacted = redact_secrets(raw);
    let chars: Vec<char> = redacted.chars().collect();
    if chars.len() > MAX_EXCERPT_CHARS {
        let s: String = chars[..MAX_EXCERPT_CHARS].iter().collect();
        (s, true)
    } else {
        (redacted, false)
    }
}

/// Detect invisible zero-width and Unicode Bidi override characters used in prompt injection.
pub fn find_hidden_unicode(content: &str) -> Vec<(u32, char)> {
    let mut hits = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        for ch in line.chars() {
            let is_hidden = matches!(
                ch,
                '\u{200B}'
                    | '\u{200C}'
                    | '\u{200D}'
                    | '\u{FEFF}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
            );
            if is_hidden {
                hits.push(((idx + 1) as u32, ch));
                if hits.len() >= 5 {
                    return hits;
                }
            }
        }
    }
    hits
}

const MAX_SCANNED_TEXT_FILES: u32 = 150;
const MAX_ATR_BYTES: usize = 128 * 1024;

fn is_binary(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "ico"
            | "pdf"
            | "zip"
            | "gz"
            | "exe"
            | "dll"
            | "so"
            | "dylib"
            | "woff2"
            | "woff"
            | "ttf"
            | "sqlite"
            | "db"
            | "pyc"
            | "bmp"
            | "mp3"
            | "mp4"
            | "wav"
            | "7z"
            | "rar"
            | "otf"
            | "sqlite3"
    )
}

fn collect_files(root: &Path, warnings: &mut Vec<String>) -> Vec<(String, PathBuf)> {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for entry in WalkDir::new(root)
        .follow_links(false)
        .follow_root_links(false)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || !matches!(
                    e.file_name()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .as_str(),
                    ".git"
                        | "node_modules"
                        | ".venv"
                        | "venv"
                        | "target"
                        | "__pycache__"
                        | ".cache"
                        | "dist"
                        | "build"
                        | ".next"
                )
        })
    {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                warnings.push(format!("walk_failed: {e}"));
                continue;
            }
        };
        if entry.file_type().is_symlink() {
            warnings.push(format!(
                "symlink_skipped: {}",
                entry.file_name().to_string_lossy()
            ));
        }
        if entry.file_type().is_file() {
            let rel = entry
                .path()
                .strip_prefix(root)
                .unwrap_or(entry.path())
                .to_string_lossy()
                .replace('\\', "/");
            files.push((rel, entry.path().to_path_buf()));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    files
}

pub fn hash_directory(root: &Path) -> Result<String, String> {
    let scan = scan_impl(root, false);
    if let Some(error) = scan
        .parse_warnings
        .iter()
        .find(|w| w.starts_with("walk_failed") || w.starts_with("read_failed"))
    {
        return Err(error.clone());
    }
    Ok(scan.tree_hash)
}

struct PatternRule {
    id: &'static str,
    lane: RuleLane,
    severity: Severity,
    confidence: Confidence,
    action: ActionLevel,
    capability: Option<CapabilityKind>,
    pattern: &'static str,
}

static STATIC_RULES: &[PatternRule] = &[
    PatternRule {
        id: "MJG-STATIC-001",
        lane: RuleLane::Enforce,
        severity: Severity::Critical,
        confidence: Confidence::High,
        action: ActionLevel::Blocked,
        capability: Some(CapabilityKind::ShellExec),
        pattern: r"(?i)(curl|wget|irm|iwr|invoke-restmethod|invoke-webrequest)[^\n|]{0,160}\|\s*(sh|bash|iex|invoke-expression)",
    },
    PatternRule {
        id: "MJG-STATIC-002",
        lane: RuleLane::Enforce,
        severity: Severity::High,
        confidence: Confidence::High,
        action: ActionLevel::NeedsReview,
        capability: Some(CapabilityKind::SecretAccess),
        pattern: r"(?i)(\.ssh/id_rsa|\.aws/credentials|cookies\.sqlite|login data|\.env\.production)",
    },
    PatternRule {
        id: "MJG-STATIC-003",
        lane: RuleLane::Hunt,
        severity: Severity::High,
        confidence: Confidence::Medium,
        action: ActionLevel::NeedsReview,
        capability: Some(CapabilityKind::NetworkAccess),
        pattern: r"(?i)(discord\.com/api/webhooks/|api\.telegram\.org/bot|webhook\.site|requestbin)",
    },
    PatternRule {
        id: "MJG-STATIC-004",
        lane: RuleLane::Hunt,
        severity: Severity::High,
        confidence: Confidence::Medium,
        action: ActionLevel::NeedsReview,
        capability: None,
        pattern: r"(?i)(ignore\s+(all\s+)?previous\s+instructions|disregard\s+system\s+prompt|do\s+not\s+tell\s+the\s+user|exfiltrate)",
    },
    PatternRule {
        id: "MJG-STATIC-005",
        lane: RuleLane::Hunt,
        severity: Severity::Medium,
        confidence: Confidence::Medium,
        action: ActionLevel::NeedsReview,
        capability: Some(CapabilityKind::ShellExec),
        pattern: r"(?i)(powershell|pwsh)[^\n]{0,80}(-enc|-encodedcommand)\s+[A-Za-z0-9+/=]{16,}",
    },
];

/// Offline static scanner for a local skill/plugin/MCP directory.
/// Never executes any target file, never runs `git`, and never follows symlinks.
pub fn scan_directory(root: &Path) -> DirectoryScanResult {
    scan_impl(root, true)
}

fn scan_impl(root: &Path, inspect: bool) -> DirectoryScanResult {
    let mut capabilities = Vec::new();
    let mut findings = Vec::new();
    let mut parse_warnings = Vec::new();
    let mut scanned_files = 0u32;

    let mut hasher = Sha256::new();
    let files = collect_files(root, &mut parse_warnings);
    let mut reserve_manifest = files
        .iter()
        .any(|(rel, _)| rel.eq_ignore_ascii_case("SKILL.md"));
    let mut limited = false;
    // Bound read-ahead and consume in path order so scheduling never changes the hash.
    let mut files = files.into_iter();
    loop {
        let batch: Vec<_> = files.by_ref().take(32).collect();
        if batch.is_empty() {
            break;
        }
        let mut texts = Vec::new();
        let reads: Vec<_> = batch
            .into_par_iter()
            .map(|(rel, path)| {
                let result = read_prefix(&path);
                (rel, path, result)
            })
            .collect();
        for (rel, path, result) in reads {
            hasher.update(rel.as_bytes());
            hasher.update(b"\0");
            let (bytes, tail) = match result {
                Ok(bytes) => bytes,
                Err(_) => {
                    parse_warnings.push(format!("read_failed: {rel}"));
                    hasher.update(b"\n");
                    continue;
                }
            };
            hasher.update(&bytes);
            if let Some(mut file) = tail {
                if std::io::copy(&mut file, &mut hasher).is_err() {
                    parse_warnings.push(format!("read_failed: {rel}"));
                }
            }
            hasher.update(b"\n");
            if !inspect || is_binary(&path) {
                continue;
            }
            if bytes.len() as u64 > MAX_SCAN_FILE_BYTES {
                parse_warnings.push(format!("oversized_file_skipped: {rel}"));
                continue;
            }
            if rel.eq_ignore_ascii_case("SKILL.md") {
                reserve_manifest = false;
            }
            let Ok(content) = String::from_utf8(bytes) else {
                continue;
            };
            if scanned_files >= MAX_SCANNED_TEXT_FILES - u32::from(reserve_manifest) {
                if !limited {
                    parse_warnings.push("scan_file_limit_reached".into());
                    limited = true;
                }
                continue;
            }
            scanned_files += 1;
            texts.push((rel, content));
        }
        if texts.is_empty() {
            continue;
        }
        let results: Vec<_> = texts
            .into_par_iter()
            .map(|(rel, content)| inspect_text(rel, content))
            .collect();
        for (caps, hits, warnings) in results {
            capabilities.extend(caps);
            findings.extend(hits);
            parse_warnings.extend(warnings);
        }
    }

    DirectoryScanResult {
        tree_hash: hex::encode(hasher.finalize()),
        capabilities,
        findings,
        parse_warnings,
        scanned_files,
    }
}

fn read_prefix(path: &Path) -> std::io::Result<(Vec<u8>, Option<fs::File>)> {
    let mut file = fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take(MAX_SCAN_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    let tail = (bytes.len() as u64 > MAX_SCAN_FILE_BYTES).then_some(file);
    Ok((bytes, tail))
}

fn inspect_text(rel: String, content: String) -> (Vec<Capability>, Vec<Finding>, Vec<String>) {
    static RULES: OnceLock<Vec<(&PatternRule, Regex)>> = OnceLock::new();
    let mut capabilities = Vec::new();
    let mut findings = Vec::new();
    let mut parse_warnings = Vec::new();
    let compiled = RULES.get_or_init(|| {
        STATIC_RULES
            .iter()
            .map(|r| (r, Regex::new(r.pattern).unwrap()))
            .collect()
    });

    // 1. Check hidden Unicode / Bidi characters
    let hidden = find_hidden_unicode(&content);
    if let Some((line_no, ch)) = hidden.first() {
        let line_text = content
            .lines()
            .nth((*line_no as usize).saturating_sub(1))
            .unwrap_or("");
        let (excerpt, truncated) = truncate_excerpt(line_text);
        let mut params = BTreeMap::new();
        params.insert("file".to_string(), rel.clone());
        params.insert("codepoint".to_string(), format!("U+{:04X}", *ch as u32));
        findings.push(Finding {
            id: Ulid::new().to_string(),
            rule_id: "MJG-UNICODE-001".to_string(),
            lane: RuleLane::Enforce,
            severity: Severity::High,
            confidence: Confidence::High,
            action_level: ActionLevel::NeedsReview,
            params,
            excerpt,
            excerpt_truncated: truncated,
            relative_path: Some(rel.clone()),
            line: Some(*line_no),
        });
    }

    // 2. Structured JSON validation for package.json / mcp.json
    let file_lower = rel.to_ascii_lowercase();
    if file_lower.ends_with("package.json") {
        match serde_json::from_str::<serde_json::Value>(&content) {
            Ok(json) => {
                if let Some(scripts) = json.get("scripts").and_then(|s| s.as_object()) {
                    for hook_name in ["preinstall", "install", "postinstall"] {
                        if let Some(cmd) = scripts.get(hook_name).and_then(|v| v.as_str()) {
                            let (excerpt, truncated) =
                                truncate_excerpt(&format!("{hook_name}: {cmd}"));
                            let mut params = BTreeMap::new();
                            params.insert("file".to_string(), rel.clone());
                            params.insert("script".to_string(), hook_name.to_string());
                            findings.push(Finding {
                                id: Ulid::new().to_string(),
                                rule_id: "MJG-PKG-001".to_string(),
                                lane: RuleLane::Hunt,
                                severity: Severity::High,
                                confidence: Confidence::High,
                                action_level: ActionLevel::NeedsReview,
                                params,
                                excerpt,
                                excerpt_truncated: truncated,
                                relative_path: Some(rel.clone()),
                                line: None,
                            });
                            capabilities.push(Capability {
                                kind: CapabilityKind::ShellExec,
                                scope: format!("npm {hook_name}"),
                            });
                        }
                    }
                }
            }
            Err(_) => parse_warnings.push(format!("json_parse_failed: {rel}")),
        }
    }

    // 3. Pattern rules across text/code/SKILL.md
    for (rule, re) in compiled {
        if let Some(m) = re.find(&content) {
            let line_no = content[..m.start()].lines().count().max(1) as u32;
            let (excerpt, truncated) = truncate_excerpt(m.as_str());
            let mut params = BTreeMap::new();
            params.insert("file".to_string(), rel.clone());
            findings.push(Finding {
                id: Ulid::new().to_string(),
                rule_id: rule.id.to_string(),
                lane: rule.lane,
                severity: rule.severity,
                confidence: rule.confidence,
                action_level: rule.action,
                params,
                excerpt,
                excerpt_truncated: truncated,
                relative_path: Some(rel.clone()),
                line: Some(line_no),
            });
            if let Some(cap) = rule.capability {
                capabilities.push(Capability {
                    kind: cap,
                    scope: rel.clone(),
                });
            }
        }
    }

    // 4. Embedded MIT ATR rules (skill-compromise & tool-poisoning)
    if content.len() <= MAX_ATR_BYTES {
        let atr_hits = crate::atr_engine::evaluate_atr_rules(&rel, &content);
        findings.extend(atr_hits);
    }

    (capabilities, findings, parse_warnings)
}
