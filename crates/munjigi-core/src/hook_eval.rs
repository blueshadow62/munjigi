use crate::types::{HookAction, HookDecision, PolicySnapshot};
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Instant;

/// Embedded high-confidence enforcement rules (compiled into binary — zero DB dependency).
struct EmbeddedRule {
    id: &'static str,
    reason_key: &'static str,
    action: HookAction,
    matcher: fn(&str, &str) -> bool,
}

fn is_secret_path(s: &str) -> bool {
    static ENV_RE: OnceLock<Regex> = OnceLock::new();
    let lower = s.to_ascii_lowercase().replace('\\', "/");
    let env_re = ENV_RE.get_or_init(|| {
        Regex::new(r#"(?:^|[\s"'/(=])\.env(?:\.[a-z0-9_-]+)?(?:$|[\s"'|;&)])"#).unwrap()
    });
    if env_re.is_match(&lower) {
        return true;
    }
    let targets = [
        "/.ssh/id_",
        "/.aws/credentials",
        "/.kube/config",
        "/.npmrc",
        "/.pypirc",
        "login data",
        "cookies.sqlite",
    ];
    targets.iter().any(|t| lower.contains(t))
}

fn is_download_exec(cmd: &str) -> bool {
    static PIPE_EXEC_RE: OnceLock<Regex> = OnceLock::new();
    let lower = cmd.to_ascii_lowercase();
    let has_dl = lower.contains("curl ")
        || lower.contains("wget ")
        || lower.contains("irm ")
        || lower.contains("invoke-restmethod")
        || lower.contains("invoke-webrequest")
        || lower.contains("iwr ");
    if !has_dl {
        return false;
    }
    let pipe_re = PIPE_EXEC_RE.get_or_init(|| {
        Regex::new(r"\|\s*(?:sudo\s+)?(?:sh|bash|zsh|iex|invoke-expression|pwsh|powershell)\b")
            .unwrap()
    });
    pipe_re.is_match(&lower)
}

fn is_encoded_powershell(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    (lower.contains("powershell") || lower.contains("pwsh"))
        && (lower.contains(" -enc ")
            || lower.contains(" -encodedcommand ")
            || lower.contains(" -e "))
}

fn is_destructive_delete(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    lower.contains("rm -rf /")
        || lower.contains("rm -rf ~")
        || lower.contains("remove-item -recurse -force c:\\")
        || lower.contains("format-volume")
        || lower.contains("git reset --hard")
        || lower.contains("git push --force")
        || lower.contains("git push -f ")
}

static EMBEDDED_RULES: &[EmbeddedRule] = &[
    EmbeddedRule {
        id: "MJG-HOOK-001",
        reason_key: "rule.MJG-HOOK-001.body",
        action: HookAction::Deny,
        matcher: |_tool, input| is_secret_path(input),
    },
    EmbeddedRule {
        id: "MJG-HOOK-002",
        reason_key: "rule.MJG-HOOK-002.body",
        action: HookAction::Deny,
        matcher: |_tool, input| is_download_exec(input),
    },
    EmbeddedRule {
        id: "MJG-HOOK-003",
        reason_key: "rule.MJG-HOOK-003.body",
        action: HookAction::Deny,
        matcher: |_tool, input| is_encoded_powershell(input),
    },
    EmbeddedRule {
        id: "MJG-HOOK-004",
        reason_key: "rule.MJG-HOOK-004.body",
        action: HookAction::Ask,
        matcher: |_tool, input| is_destructive_delete(input),
    },
];

pub fn is_policy_paused(policy: &PolicySnapshot) -> bool {
    let Some(until_str) = policy.paused_until.as_deref() else {
        return false;
    };
    DateTime::parse_from_rfc3339(until_str)
        .map(|dt| dt.with_timezone(&Utc) > Utc::now())
        .unwrap_or(false)
}

/// Evaluate a PreToolUse invocation in microseconds without opening SQLite.
pub fn evaluate_hook(
    tool_name: &str,
    tool_input_str: &str,
    policy: Option<&PolicySnapshot>,
) -> HookDecision {
    let start = Instant::now();
    let degraded = policy.is_none();

    if let Some(p) = policy {
        if is_policy_paused(p) {
            return HookDecision {
                action: HookAction::Allow,
                rule_id: None,
                reason_key: None,
                params: BTreeMap::new(),
                degraded: false,
                elapsed_us: start.elapsed().as_micros() as u64,
            };
        }
    }

    for rule in EMBEDDED_RULES {
        if let Some(p) = policy {
            if p.disabled_rule_ids.iter().any(|d| d == rule.id) {
                continue;
            }
        }
        if (rule.matcher)(tool_name, tool_input_str) {
            let mut params = BTreeMap::new();
            params.insert("tool".to_string(), tool_name.to_string());
            return HookDecision {
                action: rule.action,
                rule_id: Some(rule.id.to_string()),
                reason_key: Some(rule.reason_key.to_string()),
                params,
                degraded,
                elapsed_us: start.elapsed().as_micros() as u64,
            };
        }
    }

    HookDecision {
        action: HookAction::Allow,
        rule_id: None,
        reason_key: None,
        params: BTreeMap::new(),
        degraded,
        elapsed_us: start.elapsed().as_micros() as u64,
    }
}
