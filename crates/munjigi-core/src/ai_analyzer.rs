use crate::scanner::redact_secrets;
use crate::types::{ActionLevel, AiAnalyzerInfo, DeepAnalysisResult};
use chrono::Utc;
use std::io::Write;
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn resolve_cli_bin(bin: &str) -> Option<String> {
    #[cfg(target_os = "windows")]
    let candidates = [format!("{bin}.exe"), format!("{bin}.cmd"), bin.to_string()];
    #[cfg(not(target_os = "windows"))]
    let candidates = [bin.to_string()];

    for cand in candidates {
        let mut cmd = Command::new(&cand);
        cmd.arg("--version");
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if let Ok(o) = cmd.output() {
            if o.status.success() {
                return Some(cand);
            }
        }
    }
    None
}

fn probe_cli(bin: &str) -> (bool, Option<String>) {
    let Some(resolved) = resolve_cli_bin(bin) else {
        return (false, None);
    };
    let mut cmd = Command::new(&resolved);
    cmd.arg("--version");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(o) if o.status.success() => {
            let line = String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            (true, if line.is_empty() { None } else { Some(line) })
        }
        _ => (false, None),
    }
}

/// Detect subscribed local AI CLIs (Claude Code, Codex, Gemini CLI) available for opt-in deep review.
pub fn detect_ai_analyzers() -> Vec<AiAnalyzerInfo> {
    let (claude_ok, claude_ver) = probe_cli("claude");
    let (codex_ok, codex_ver) = probe_cli("codex");
    let (gemini_ok, gemini_ver) = probe_cli("gemini");

    vec![
        AiAnalyzerInfo {
            id: "claude-cli".to_string(),
            display_name: "Claude Code (구독 CLI)".to_string(),
            available: claude_ok,
            version: claude_ver,
        },
        AiAnalyzerInfo {
            id: "codex-cli".to_string(),
            display_name: "Codex (구독 CLI)".to_string(),
            available: codex_ok,
            version: codex_ver,
        },
        AiAnalyzerInfo {
            id: "gemini-cli".to_string(),
            display_name: "Gemini CLI".to_string(),
            available: gemini_ok,
            version: gemini_ver,
        },
    ]
}

/// Run an opt-in, read-only deep security explanation using the user's subscribed local AI CLI.
/// Secrets are redacted before sending, and tools are disabled so the analyzer cannot touch files.
pub fn deep_analyze_with_ai(
    analyzer_id: &str,
    asset_name: &str,
    summary_text: &str,
    locale: &str,
) -> Result<DeepAnalysisResult, String> {
    let redacted = redact_secrets(summary_text);
    let bounded: String = redacted.chars().take(4000).collect();
    let lang_hint = match locale {
        "en" => "English",
        "ja" => "Japanese",
        "zh-CN" => "Simplified Chinese",
        "zh-TW" => "Traditional Chinese",
        "es" => "Spanish",
        "fr" => "French",
        "de" => "German",
        "pt-BR" => "Brazilian Portuguese",
        "ru" => "Russian",
        "vi" => "Vietnamese",
        "id" => "Indonesian",
        "it" => "Italian",
        "pl" => "Polish",
        "tr" => "Turkish",
        _ => "Korean",
    };

    let prompt = format!(
        "You are a security reviewer for Munjigi (AI skill/MCP guard). \
Analyze the following static scan summary for `{asset_name}` ONLY. Do NOT execute anything or access files. \
Respond in {lang_hint} in 3 concise bullet points: (1) What this skill/tool appears to do, (2) Real security risks vs likely false positives, (3) Recommended user action (Block / Review / Allow). \
Start your first line with VERDICT: BLOCK, VERDICT: REVIEW, or VERDICT: SAFE.\n\n---\n{bounded}\n---"
    );

    let mut cmd = match analyzer_id {
        "claude-cli" => {
            let bin = resolve_cli_bin("claude").ok_or_else(|| "claude_cli_not_found".to_string())?;
            let mut c = Command::new(bin);
            c.args(["-p", "--permission-mode", "plan", "--tools", ""]);
            c
        }
        "codex-cli" => {
            let bin = resolve_cli_bin("codex").ok_or_else(|| "codex_cli_not_found".to_string())?;
            let mut c = Command::new(bin);
            c.args(["exec", "--sandbox", "read-only", "--skip-git-repo-check"]);
            c
        }
        "gemini-cli" => {
            let bin = resolve_cli_bin("gemini").ok_or_else(|| "gemini_cli_not_found".to_string())?;
            let mut c = Command::new(bin);
            c.args(["-p", &prompt]);
            c
        }
        _ => return Err(format!("unsupported_analyzer: {analyzer_id}")),
    };

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("analyzer_launch_failed ({analyzer_id}): {e}"))?;

    if analyzer_id != "gemini-cli" {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(prompt.as_bytes());
        }
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("analyzer_wait_failed: {e}"))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "analyzer_failed: {}",
            err.chars().take(240).collect::<String>()
        ));
    }

    let raw_text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let upper = raw_text.to_ascii_uppercase();
    let verdict = if upper.contains("VERDICT: BLOCK") {
        ActionLevel::Blocked
    } else if upper.contains("VERDICT: REVIEW") {
        ActionLevel::NeedsReview
    } else {
        ActionLevel::Info
    };

    Ok(DeepAnalysisResult {
        analyzer_id: analyzer_id.to_string(),
        verdict,
        explanation: redact_secrets(&raw_text),
        analyzed_at: Utc::now().to_rfc3339(),
    })
}
