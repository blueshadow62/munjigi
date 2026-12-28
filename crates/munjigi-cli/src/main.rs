use munjigi_core::github_scan::scan_target_input;
use munjigi_core::hook_eval::evaluate_hook;
use munjigi_core::hooks::{munjigi_data_dir, write_spool_event};
use munjigi_core::{ActionLevel, HookAction, PolicySnapshot};
use serde_json::Value;
use std::io::{self, Read};
use std::panic;
use std::process;

fn load_policy_snapshot() -> Option<PolicySnapshot> {
    let path = munjigi_data_dir().join("policy_snapshot.json");
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<PolicySnapshot>(&raw).ok()
}

fn run_scan_command(args: &[String]) -> i32 {
    let json_mode = args.iter().any(|a| a == "--json");
    let target = args
        .iter()
        .skip(2)
        .find(|a| !a.starts_with('-'))
        .map(|s| s.as_str())
        .unwrap_or(".");

    match scan_target_input(target) {
        Ok(detail) => {
            if json_mode {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&detail).unwrap_or_else(|_| "{}".to_string())
                );
            } else {
                let verdict = match detail.summary.action_level {
                    ActionLevel::Blocked => "BLOCKED",
                    ActionLevel::NeedsReview => "NEEDS_REVIEW",
                    ActionLevel::Info => "NO_KNOWN_ISSUES",
                };
                println!(
                    "[Munjigi Scan] {} | verdict={} | findings={} | hash={}",
                    detail.summary.name,
                    verdict,
                    detail.findings.len(),
                    &detail.summary.content_hash[..detail.summary.content_hash.len().min(16)]
                );
                for f in &detail.findings {
                    println!(
                        "  - [{:?}] {} ({}:{}) {}",
                        f.action_level,
                        f.rule_id,
                        f.relative_path.as_deref().unwrap_or("-"),
                        f.line.unwrap_or(0),
                        f.excerpt
                    );
                }
                for w in &detail.parse_warnings {
                    println!("  ! warning: {w}");
                }
            }
            if detail.summary.action_level == ActionLevel::Blocked {
                2
            } else {
                0
            }
        }
        Err(err) => {
            if json_mode {
                println!("{}", serde_json::json!({ "error": err }));
            } else {
                eprintln!("[Munjigi Scan Error] {err}");
            }
            1
        }
    }
}

fn run_hook() -> i32 {
    let mut stdin_buf = String::new();
    if io::stdin().read_to_string(&mut stdin_buf).is_err() {
        return 0;
    }
    let parsed: Value = serde_json::from_str(&stdin_buf).unwrap_or(Value::Null);
    let agy = parsed.get("toolCall").filter(|call| call.is_object());
    let tool_name = agy
        .map_or_else(|| parsed.get("tool_name"), |call| call.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let tool_input = agy
        .map_or_else(|| parsed.get("tool_input"), |call| call.get("args"))
        .map(|v| v.to_string())
        .unwrap_or_else(|| stdin_buf.clone());

    let policy = load_policy_snapshot();
    let decision = evaluate_hook(tool_name, &tool_input, policy.as_ref());

    if decision.action != HookAction::Allow {
        let host = if agy.is_some() {
            "antigravity-cli"
        } else {
            "claude-code"
        };
        let _ = write_spool_event(host, tool_name, &decision);
    }

    if agy.is_some() {
        let action = match decision.action {
            HookAction::Allow => "allow",
            HookAction::Deny => "deny",
            HookAction::Ask => "ask",
        };
        let mut response = serde_json::json!({ "decision": action });
        if let Some(rule) = decision.rule_id {
            response["reason"] = Value::String(format!("[Munjigi] {rule}"));
        }
        println!("{response}");
        return 0;
    }

    match decision.action {
        HookAction::Allow => 0,
        HookAction::Deny => {
            let out = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": format!(
                        "[Munjigi] Blocked by rule {} ({}us)",
                        decision.rule_id.as_deref().unwrap_or("UNKNOWN"),
                        decision.elapsed_us
                    )
                }
            });
            println!("{out}");
            0
        }
        HookAction::Ask => {
            let out = serde_json::json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": format!(
                        "[Munjigi] Review required by rule {} ({}us)",
                        decision.rule_id.as_deref().unwrap_or("UNKNOWN"),
                        decision.elapsed_us
                    )
                }
            });
            println!("{out}");
            0
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.get(1).map(|s| s.as_str()) == Some("scan") {
        process::exit(run_scan_command(&args));
    }

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("munjigi-cli {}", env!("CARGO_PKG_VERSION"));
        process::exit(0);
    }

    if args.iter().any(|a| a == "--self-test") {
        let decision = evaluate_hook("Read", r#"{"file_path":"C:\\project\\.env"}"#, None);
        println!("{}", serde_json::to_string(&decision).unwrap_or_default());
        process::exit(if decision.action == HookAction::Deny {
            0
        } else {
            1
        });
    }

    // Catch panics so exit code 101 never silently bypasses high-risk rules.
    let result = panic::catch_unwind(run_hook);
    match result {
        Ok(code) => process::exit(code),
        Err(_) => {
            eprintln!("[Munjigi] Internal panic caught in guard-cli");
            process::exit(2);
        }
    }
}
