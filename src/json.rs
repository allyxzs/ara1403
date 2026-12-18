//! Minimal JSON helpers (no external crates): read the plan query.
use crate::nucleo::{plan, Plan, DEMO_FROM};

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Parse {"from":"2026-12-18","kind":"all|solar|lunar"} (fields optional).
pub fn parse_query(input: &str) -> Result<Plan, String> {
    if !input.contains('{') { return Err("expected a JSON object".into()); }
    let from = field_str(input, "from").unwrap_or_else(|| DEMO_FROM.to_string());
    let kind = field_str(input, "kind").unwrap_or_else(|| "all".to_string());
    plan(&from, &kind)
}
