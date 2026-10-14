use crate::check::{CheckOutcome, Verdict};

const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GRAY: &str = "\x1b[90m";
const RESET: &str = "\x1b[0m";

fn marker(verdict: &Verdict) -> (&'static str, &'static str) {
    match verdict {
        Verdict::Found => (GREEN, "[+]"),
        Verdict::NotFound => (RED, "[-]"),
        Verdict::Unknown => (YELLOW, "[?]"),
        Verdict::Skipped => (GRAY, "[~]"),
        Verdict::NetError => (GRAY, "[!]"),
    }
}

pub fn print_text(username: &str, outcomes: &[CheckOutcome], show_all: bool) {
    println!("{}", username);
    for outcome in outcomes {
        let visible = show_all
            || matches!(outcome.verdict, Verdict::Found | Verdict::Unknown | Verdict::NetError);
        if !visible {
            continue;
        }
        let (color, mark) = marker(&outcome.verdict);
        println!("  {color}{mark}{RESET} {} {}", outcome.site, outcome.url);
    }
}

pub fn to_json(results: &[(String, Vec<CheckOutcome>)]) -> serde_json::Value {
    serde_json::Value::Array(
        results
            .iter()
            .map(|(username, outcomes)| {
                serde_json::json!({
                    "username": username,
                    "results": outcomes.iter().map(|outcome| serde_json::json!({
                        "site": outcome.site,
                        "url": outcome.url,
                        "verdict": outcome.verdict.label(),
                    })).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}
