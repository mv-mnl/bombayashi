//! Application-independent data acquisition, all 54 live/hybrid/local providers,
//! host/GPU telemetry, HTTP/JSON custom probe, tectonic plates, and declarative
//! archive pack loaders (`MIT OR Apache-2.0`).

pub mod archives;
pub mod geo;
pub mod http;
pub mod metrics;
pub mod places;
pub mod plates;
pub mod probe;
pub mod providers;
pub mod registry;
pub mod snapshot;

pub mod asset_codec {
    pub use worlddata_model::codec::*;
}

pub mod astro {
    pub use worlddata_model::astro::*;
}

pub mod orbit {
    pub use worlddata_model::orbit::*;
}

pub mod model {
    pub use crate::snapshot::{ExtPayload, Snapshot, SnapshotLookup};
    pub use worlddata_model::*;
}

pub mod config {
    pub use worlddata_model::config::*;

    pub type Config = worlddata_model::SourceConfig;

    pub fn valid_river_station(id: &str) -> bool {
        ((8..=15).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()))
            || crate::providers::river::valid_extra(id)
    }
}

use worlddata_catalog::ChannelMeta;
use worlddata_model::{AirCity, Observation, TreasuryCurve};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceError {
    pub message: String,
    pub retry_after: Option<u64>,
}

impl SourceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry_after: None,
        }
    }

    pub fn with_retry_after(mut self, seconds: Option<u64>) -> Self {
        self.retry_after = seconds;
        self
    }
}

impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SourceError {}

impl From<providers::FeedError> for SourceError {
    fn from(err: providers::FeedError) -> Self {
        Self {
            message: err.message,
            retry_after: err.retry_after,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SourcePayload {
    Snapshot(Box<snapshot::Snapshot>),
    Treasury(TreasuryCurve),
    AirQuality(Vec<AirCity>),
    Observation(Observation),
}

#[derive(Debug, Clone)]
pub struct AcquiredData {
    pub source_key: &'static str,
    pub source_label: &'static str,
    pub observed_unix: u64,
    pub lines: Vec<String>,
    pub payload: SourcePayload,
    pub retry_after: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct FetchContext {
    pub config: worlddata_model::SourceConfig,
    pub place: usize,
    pub probe: probe::ProbeSpec,
    pub probe_host: String,
    pub finnhub_token: Option<String>,
    pub opensky_credentials: Option<(String, String)>,
    /// When `true`, `SourceRegistry::poll` blocks non-open/non-commercial free APIs
    /// (`!ProviderMeta::commercial_ok`) before issuing any network request.
    pub commercial_only: bool,
}

impl Default for FetchContext {
    fn default() -> Self {
        Self {
            config: worlddata_model::SourceConfig::default(),
            place: 0,
            probe: probe::ProbeSpec::default(),
            probe_host: "cloudflare.com".into(),
            finnhub_token: None,
            opensky_credentials: None,
            commercial_only: false,
        }
    }
}

pub trait DataSource: Send + Sync {
    fn key(&self) -> &'static str;

    fn meta(&self) -> Option<&'static ChannelMeta> {
        worlddata_catalog::channel_by_key(self.key())
    }

    fn fetch_with(
        &self,
        agent: &ureq::Agent,
        ctx: &FetchContext,
    ) -> Result<AcquiredData, SourceError>;

    fn fetch(&self, agent: &ureq::Agent) -> Result<AcquiredData, SourceError> {
        self.fetch_with(agent, &FetchContext::default())
    }
}
