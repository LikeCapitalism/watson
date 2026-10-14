use crate::site::{ErrorType, Site};
use regex::Regex;

const BASELINE_USERNAME: &str = "qxzj47wnotexist9k2m";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Found,
    NotFound,
    Unknown,
    Skipped,
    NetError,
}

impl Verdict {
    pub fn label(&self) -> &'static str {
        match self {
            Verdict::Found => "found",
            Verdict::NotFound => "not_found",
            Verdict::Unknown => "unknown",
            Verdict::Skipped => "skipped",
            Verdict::NetError => "error",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CheckOutcome {
    pub site: String,
    pub url: String,
    pub verdict: Verdict,
}

async fn looks_present(client: &reqwest::Client, site: &Site, username: &str) -> Option<bool> {
    let url = site.profile_url(username);
    let response = client.get(&url).send().await.ok()?;

    match site.error_type {
        ErrorType::StatusCode => Some(response.status() != reqwest::StatusCode::NOT_FOUND),
        ErrorType::Message => {
            let status_ok = response.status().is_success();
            let body = response.text().await.ok()?;
            let needle = site.error_msg.as_deref().unwrap_or_default();
            Some(status_ok && !body.contains(needle))
        }
        ErrorType::ResponseUrl => {
            let final_url = response.url().to_string();
            let needle = site.error_url.as_deref().unwrap_or_default();
            Some(!final_url.contains(needle))
        }
    }
}

pub async fn probe_baseline_trustworthy(client: &reqwest::Client, site: &Site) -> bool {
    match looks_present(client, site, BASELINE_USERNAME).await {
        Some(present) => !present,
        None => false,
    }
}

pub async fn check_site(
    client: &reqwest::Client,
    site: &Site,
    username: &str,
    baseline_trustworthy: bool,
) -> CheckOutcome {
    let url = site.profile_url(username);

    if let Some(pattern) = &site.regex_check {
        let matches = Regex::new(pattern)
            .map(|re| re.is_match(username))
            .unwrap_or(true);
        if !matches {
            return CheckOutcome {
                site: site.name.clone(),
                url,
                verdict: Verdict::Skipped,
            };
        }
    }

    let verdict = match looks_present(client, site, username).await {
        Some(true) if baseline_trustworthy => Verdict::Found,
        Some(true) => Verdict::Unknown,
        Some(false) => Verdict::NotFound,
        None => Verdict::NetError,
    };

    CheckOutcome {
        site: site.name.clone(),
        url,
        verdict,
    }
}
