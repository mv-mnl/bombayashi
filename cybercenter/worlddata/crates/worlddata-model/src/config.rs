//! Application-independent provider query configuration and target validators.
use crate::ServiceId;
use serde::{Deserialize, Serialize};

pub const COASTAL_DEFAULT_STATION: &str = "9414290";
pub const WAVE_DEFAULT_STATION: &str = "46026";
pub const RIVER_DEFAULT_STATION: &str = "01646500";
pub const RELEASE_MAX_REPOS: usize = 12;
pub const RELEASE_DEFAULT_REPOS: [&str; 4] = [
    "masterhej/whodis",
    "masterhej/stratacat",
    "masterhej/cybercenter",
    "masterhej/aeris",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct City {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

pub type GeoCity = City;

/// Upstream provider selection policy shared across open-source and commercial builds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedProfile {
    /// Open-source / personal dashboard defaults (best free community endpoints).
    #[default]
    Community,
    /// Commercial distribution defaults (strictly open/commercial-cleared backends;
    /// paid/non-commercial feeds require operator-supplied API keys or custom endpoints).
    Commercial,
}

impl FeedProfile {
    pub const fn is_commercial(self) -> bool {
        matches!(self, Self::Commercial)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Community => "Community",
            Self::Commercial => "Commercial",
        }
    }
}

/// Optional operator-configured endpoint overrides (e.g., commercial API plans
/// or self-hosted Open-Meteo / ADS-B / market data instances).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomEndpoints {
    pub weather: Option<String>,
    pub air_quality: Option<String>,
    pub flights: Option<String>,
    pub stocks: Option<String>,
}

/// Validates an operator-supplied endpoint URL. Accepts HTTPS URLs anywhere or
/// plain HTTP strictly on localhost loopback for self-hosted services.
pub fn valid_custom_endpoint(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.len() > 512 || trimmed.bytes().any(|b| b <= 32 || b == 127) {
        return false;
    }
    if let Some(rest) = trimmed.strip_prefix("https://") {
        return !rest.is_empty() && !rest.starts_with('/') && !rest.starts_with('@');
    }
    if let Some(rest) = trimmed.strip_prefix("http://") {
        let host = rest.split(['/', '?']).next().unwrap_or("");
        let bare = host
            .strip_prefix('[')
            .and_then(|s| s.split(']').next())
            .unwrap_or_else(|| host.split(':').next().unwrap_or(""));
        return matches!(bare, "localhost" | "127.0.0.1" | "::1");
    }
    false
}

/// Minimal app-independent configuration slice passed into live providers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SourceConfig {
    pub cities: Vec<City>,
    pub symbols: Vec<String>,
    pub satellites: Vec<String>,
    pub status_services: Vec<String>,
    pub release_repos: Vec<String>,
    pub coastal_station: Option<String>,
    pub wave_station: Option<String>,
    pub river_station: Option<String>,
    pub air_cities: Vec<City>,
    pub provider_place: usize,
    #[serde(default)]
    pub profile: FeedProfile,
    #[serde(default)]
    pub endpoints: CustomEndpoints,
}

pub fn valid_release_repo(value: &str) -> bool {
    let Some((owner, repo)) = value.trim().split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && owner.len() <= 39
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !repo.is_empty()
        && repo.len() <= 100
        && !matches!(repo, "." | "..")
        && repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Registry targets are explicit so an npm package never shadows a GitHub slug.
pub fn npm_release_name(value: &str) -> Option<&str> {
    let name = value.trim().strip_prefix("npm:")?;
    let valid_segment = |segment: &str| {
        !segment.is_empty()
            && segment.as_bytes()[0].is_ascii_alphanumeric()
            && segment
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    if name.len() > 120 {
        return None;
    }
    if let Some(scope) = name.strip_prefix('@') {
        let (org, package) = scope.split_once('/')?;
        (valid_segment(org) && valid_segment(package)).then_some(name)
    } else {
        valid_segment(name).then_some(name)
    }
}

pub fn pypi_release_name(value: &str) -> Option<&str> {
    let name = value.trim().strip_prefix("pypi:")?;
    (name.len() <= 120
        && name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')))
    .then_some(name)
}

fn canonical_pypi_name(name: &str) -> String {
    let mut name_out = String::with_capacity(name.len());
    for b in name.bytes() {
        if matches!(b, b'.' | b'_' | b'-') {
            if !name_out.ends_with('-') {
                name_out.push('-');
            }
        } else {
            name_out.push(b.to_ascii_lowercase().into());
        }
    }
    name_out
}

pub fn valid_release_target(value: &str) -> bool {
    valid_release_repo(value)
        || npm_release_name(value).is_some()
        || pypi_release_name(value).is_some()
}

pub fn release_repositories(configured: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for repo in configured.iter().filter(|s| valid_release_target(s)) {
        let repo = if let Some(package) = pypi_release_name(repo) {
            format!("pypi:{}", canonical_pypi_name(package))
        } else {
            repo.trim().to_ascii_lowercase()
        };
        if !out.contains(&repo) {
            out.push(repo);
        }
        if out.len() == RELEASE_MAX_REPOS {
            break;
        }
    }
    if out.is_empty() {
        out.extend(RELEASE_DEFAULT_REPOS.map(str::to_owned));
    }
    out
}

pub fn status_targets(configured: &[String]) -> Vec<ServiceId> {
    let mut ids = Vec::new();
    for id in configured.iter().filter_map(|s| ServiceId::parse(s)) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if ids.is_empty() {
        ids.extend(ServiceId::DEFAULT);
    }
    ids
}

pub fn valid_wave_station(id: &str) -> bool {
    let id = id.trim();
    id.len() == 5 && id.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_endpoint_validator_accepts_https_and_loopback_http_only() {
        assert!(valid_custom_endpoint(
            "https://api.met.no/weatherapi/locationforecast/2.0/compact"
        ));
        assert!(valid_custom_endpoint(
            "https://customer-api.open-meteo.com/v1/forecast"
        ));
        assert!(valid_custom_endpoint(
            "http://localhost:8080/v1/air-quality"
        ));
        assert!(valid_custom_endpoint("http://127.0.0.1:9000/v2/all"));
        assert!(valid_custom_endpoint("http://[::1]:8080/api"));
        assert!(!valid_custom_endpoint("http://example.com/v1/forecast"));
        assert!(!valid_custom_endpoint("file:///etc/passwd"));
        assert!(!valid_custom_endpoint("https://bad host/v1"));
        assert!(!valid_custom_endpoint(""));
    }
}
