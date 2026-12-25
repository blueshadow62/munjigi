use crate::scanner::truncate_excerpt;
use crate::types::{ActionLevel, Confidence, Finding, RuleLane, Severity};
use fancy_regex::RegexBuilder as FancyRegexBuilder;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use ulid::Ulid;

include!(concat!(env!("OUT_DIR"), "/embedded_atr_rules.rs"));

enum CompiledPattern {
    Linear(Regex),
    Fancy(fancy_regex::Regex),
}

impl CompiledPattern {
    fn find_str<'a>(&self, text: &'a str) -> Option<(usize, &'a str)> {
        match self {
            CompiledPattern::Linear(re) => re.find(text).map(|m| (m.start(), m.as_str())),
            CompiledPattern::Fancy(re) => re
                .find(text)
                .ok()
                .flatten()
                .map(|m| (m.start(), m.as_str())),
        }
    }
}

struct AtrRule {
    id: String,
    title: String,
    lane: RuleLane,
    severity: Severity,
    patterns: Vec<CompiledPattern>,
}

fn parse_simple_atr_yaml(yaml: &str) -> Option<AtrRule> {
    let mut id = String::new();
    let mut title = String::new();
    let mut status = String::from("experimental");
    let mut severity = Severity::Medium;
    let mut raw_patterns: Vec<String> = Vec::new();

    let lines: Vec<&str> = yaml.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if let Some(v) = trimmed.strip_prefix("id:") {
            if id.is_empty() {
                id = v.trim().trim_matches('"').trim_matches('\'').to_string();
            }
        } else if let Some(v) = trimmed.strip_prefix("title:") {
            if title.is_empty() {
                title = v.trim().trim_matches('"').trim_matches('\'').to_string();
            }
        } else if let Some(v) = trimmed.strip_prefix("status:") {
            status = v.trim().trim_matches('"').trim_matches('\'').to_ascii_lowercase();
        } else if let Some(v) = trimmed.strip_prefix("severity:") {
            severity = match v.trim().trim_matches('"').trim_matches('\'').to_ascii_lowercase().as_str() {
                "critical" => Severity::Critical,
                "high" => Severity::High,
                "low" => Severity::Low,
                _ => Severity::Medium,
            };
        } else if let Some(v) = trimmed.strip_prefix("value:") {
            let val = v.trim();
            if val == ">-" || val == ">" || val == "|-" || val == "|" {
                if i + 1 < lines.len() {
                    let next = lines[i + 1].trim();
                    if !next.is_empty() && !next.starts_with('-') {
                        raw_patterns.push(next.trim_matches('"').trim_matches('\'').to_string());
                    }
                }
            } else if !val.is_empty() {
                raw_patterns.push(val.trim_matches('"').trim_matches('\'').to_string());
            }
        }
        i += 1;
    }

    if id.is_empty() || raw_patterns.is_empty() {
        return None;
    }

    let lane = if status == "stable" {
        RuleLane::Enforce
    } else {
        RuleLane::Hunt
    };

    let mut compiled = Vec::new();
    for pat in raw_patterns.into_iter().take(6) {
        if pat.len() < 6 || pat.len() > 400 {
            continue;
        }
        if let Ok(re) = Regex::new(&pat) {
            compiled.push(CompiledPattern::Linear(re));
        } else if let Ok(fre) = FancyRegexBuilder::new(&pat).backtrack_limit(10_000).build() {
            compiled.push(CompiledPattern::Fancy(fre));
        }
    }

    if compiled.is_empty() {
        return None;
    }

    Some(AtrRule {
        id,
        title,
        lane,
        severity,
        patterns: compiled,
    })
}

fn loaded_rules() -> &'static Vec<AtrRule> {
    static RULES: OnceLock<Vec<AtrRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        EMBEDDED_ATR_YAMLS
            .iter()
            .filter_map(|raw| parse_simple_atr_yaml(raw))
            .collect()
    })
}

pub fn atr_rule_count() -> usize {
    loaded_rules().len()
}

/// Evaluate embedded MIT ATR rules against a scanned file's content.
pub fn evaluate_atr_rules(rel_path: &str, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for rule in loaded_rules() {
        for pat in &rule.patterns {
            if let Some((start, matched)) = pat.find_str(content) {
                let line_no = content[..start].lines().count().max(1) as u32;
                let (excerpt, truncated) = truncate_excerpt(matched);
                let mut params = BTreeMap::new();
                params.insert("file".to_string(), rel_path.to_string());
                params.insert("ruleTitle".to_string(), rule.title.clone());
                let action_level = match (rule.lane, rule.severity) {
                    (RuleLane::Enforce, Severity::Critical) => ActionLevel::Blocked,
                    _ => ActionLevel::NeedsReview,
                };
                findings.push(Finding {
                    id: Ulid::new().to_string(),
                    rule_id: rule.id.clone(),
                    lane: rule.lane,
                    severity: rule.severity,
                    confidence: if rule.lane == RuleLane::Enforce {
                        Confidence::High
                    } else {
                        Confidence::Medium
                    },
                    action_level,
                    params,
                    excerpt,
                    excerpt_truncated: truncated,
                    relative_path: Some(rel_path.to_string()),
                    line: Some(line_no),
                });
                break; // One finding per ATR rule per file
            }
        }
    }
    findings
}
