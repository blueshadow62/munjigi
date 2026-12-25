use munjigi_core::hook_eval::evaluate_hook;
use munjigi_core::hooks::{munjigi_data_dir, write_spool_event};
use munjigi_core::{HookAction, PolicySnapshot};
use serde_json::Value;
use std::io::{self, Read};
use std::panic;
use std::process;

fn load_policy_snapshot() -> Option<PolicySnapshot> {
    let path = munjigi_data_dir().join("policy_snapshot.json");
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<PolicySnapshot>(&raw).ok()
}

fn run_hook() -> i32 {
    let mut stdin_buf = String::new();
    if io::stdin().read_to_string(&mut stdin_buf).is_err() {
        return 0;
    }
    let parsed: Value = serde_json::from_str(&stdin_buf).unwrap_or(Value::Null);
    let tool_name = parsed
        .get("tool_name")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let tool_input = parsed
        .get("tool_input")
        .map(|v| v.to_string())
        .unwrap_or_else(|| stdin_buf.clone());

    let policy = load_policy_snapshot();
    let decision = evaluate_hook(tool_name, &tool_input, policy.as_ref());

    if decision.action != HookAction::Allow {
        let _ = write_spool_event("claude-code", tool_name, &decision);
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
    if args.iter().any(|a| a == "--self-test") {
        let decision = evaluate_hook("Read", r#"{"file_path":"C:\\project\\.env"}"#, None);
        println!("{}", serde_json::to_string(&decision).unwrap_or_default());
        process::exit(if decision.action == HookAction::Deny { 0 } else { 1 });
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
