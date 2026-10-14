use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorType {
    StatusCode,
    Message,
    ResponseUrl,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Site {
    pub name: String,
    pub url: String,
    pub probe_url: Option<String>,
    pub error_type: ErrorType,
    pub error_msg: Option<String>,
    pub error_url: Option<String>,
    pub regex_check: Option<String>,
}

impl Site {
    pub fn profile_url(&self, username: &str) -> String {
        self.url.replace("{}", username)
    }

    pub fn fetch_url(&self, username: &str) -> String {
        match &self.probe_url {
            Some(probe) => probe.replace("{}", username),
            None => self.profile_url(username),
        }
    }
}

pub fn load_embedded() -> Vec<Site> {
    let raw = include_str!("../data/sites.json");
    serde_json::from_str(raw).expect("embedded data/sites.json must be valid")
}

pub fn load_from_path(path: &str) -> std::io::Result<Vec<Site>> {
    let raw = std::fs::read_to_string(path)?;
    let sites = serde_json::from_str(&raw).expect("sites file must be valid json");
    Ok(sites)
}
