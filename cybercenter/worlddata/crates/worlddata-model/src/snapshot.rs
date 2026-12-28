//! Application-independent normalized observation payloads shared across
//! CyberCenter, WorldCenter, and standalone WorldData consumers.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn now_unix() -> u64 {
    now()
}

pub fn sanitize(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(240).collect()
}

pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Default,
    Demo,
    Live,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
    pub label: String,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbit: Option<Arc<Orbit>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aircraft: Option<Arc<Aircraft>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Orbit {
    pub norad: u64,
    pub normal: [f64; 3],
    pub eccentricity: [f64; 3],
    pub semilatus_km: f64,
    pub period_min: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Aircraft {
    pub icao: String,
    pub country: String,
    pub altitude_m: Option<f64>,
    pub heading: Option<f64>,
    pub speed_ms: Option<f64>,
    pub on_ground: Option<bool>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub registration: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub aircraft_type: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub operator: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub squawk: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baro_rate_fpm: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub emergency: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ForecastDay {
    pub date: String,
    pub code: Option<u64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub rain_pct: Option<f64>,
    pub wind_ms: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkyHour {
    /// Low, middle and high cloud percentages can overlap.
    pub clouds: [Option<f64>; 3],
    pub cover: Option<f64>,
    pub humidity: Option<f64>,
    pub dew_c: Option<f64>,
    pub visibility_km: Option<f64>,
    pub pressure: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ForecastHour {
    #[serde(default)]
    pub sky: SkyHour,
    pub local_time: String,
    pub temperature: Option<f64>,
    pub rain_pct: Option<f64>,
    pub precipitation_mm: Option<f64>,
    pub wind_ms: Option<f64>,
    pub gust_ms: Option<f64>,
    pub uv: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CityWeather {
    pub city: String,
    pub temperature: f64,
    pub code: Option<u64>,
    pub feels: Option<f64>,
    pub humidity: Option<f64>,
    pub wind_ms: Option<f64>,
    pub wind_deg: Option<f64>,
    pub local_time: String,
    pub days: Vec<ForecastDay>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hours: Vec<ForecastHour>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportedSource {
    pub address: String,
    pub reports: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ThreatIp {
    pub ip: String,
    pub country: String,
    pub category: String,
    pub top_threat: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub threats: Vec<String>,
    #[serde(default)]
    pub asn: u64,
    #[serde(default)]
    pub as_name: String,
    #[serde(default)]
    pub sensors: u32,
    #[serde(default)]
    pub first_seen: String,
    #[serde(default)]
    pub last_seen: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Indicators {
    pub total: usize,
    pub online: usize,
    pub families: std::collections::BTreeMap<String, usize>,
    #[serde(default)]
    pub countries: std::collections::BTreeMap<String, usize>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub categories: std::collections::BTreeMap<String, usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<ThreatIp>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ThreatReport {
    pub sources: Option<Vec<ReportedSource>>,
    pub indicators: Option<Indicators>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeismicKind {
    #[default]
    Earthquake,
    Volcano,
    SubmarineVolcano,
    PlateShift,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SeismicEvent {
    pub id: String,
    pub kind: SeismicKind,
    pub name: String,
    pub region: String,
    pub lat: f64,
    pub lon: f64,
    pub magnitude: f64,
    pub depth_km: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub plate: String,
    #[serde(default)]
    pub slip_mm_yr: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alert: String,
    #[serde(default)]
    pub tsunami: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    #[serde(default)]
    pub observed: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SeismicReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<SeismicCoverage>,
    pub events: Vec<SeismicEvent>,
    pub quake_count: usize,
    pub volcano_count: usize,
    pub submarine_count: usize,
    pub plate_shift_count: usize,
    pub max_magnitude: f64,
    pub tsunami_alerts: usize,
}

/// Which network responses contributed to this composite seismic snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeismicCoverage {
    pub quake_week: bool,
    pub quake_day: bool,
    pub eonet: bool,
    pub hans: bool,
    pub gdacs: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StormPoint {
    pub lat: f64,
    pub lon: f64,
    pub wind_kt: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub time: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cyclone {
    pub id: String,
    pub name: String,
    pub basin: String,
    pub category: String,
    pub saffir_level: u8,
    pub lat: f64,
    pub lon: f64,
    pub wind_kt: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gust_kt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading_deg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_kt: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alert: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub region: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precip_mm_h: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub updated: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub track: Vec<StormPoint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub radar_grid: Vec<u8>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RadarReport {
    pub cyclones: Vec<Cyclone>,
    pub active_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub global_grid: Vec<u8>,
    #[serde(default)]
    pub global_w: u16,
    #[serde(default)]
    pub global_h: u16,
    #[serde(default)]
    pub radar_stamp: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub radar_source: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoastalDatum {
    #[default]
    Mllw,
    Chart,
    Lat,
}

impl CoastalDatum {
    pub const fn interval_secs(self) -> u64 {
        match self {
            Self::Mllw => 360,
            Self::Chart | Self::Lat => 600,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Mllw => "MLLW",
            Self::Chart => "CD",
            Self::Lat => "LAT",
        }
    }

    pub const fn agency(self) -> &'static str {
        match self {
            Self::Mllw => "NOAA",
            Self::Chart => "Kartverket",
            Self::Lat => "Queensland",
        }
    }

    pub const fn archive(self) -> &'static str {
        match self {
            Self::Mllw => "NOAA CO-OPS / preliminary archive / 2026-12-21",
            Self::Chart => {
                "Kartverket / Norwegian Mapping Authority, Hydrographic Service / archive / 2026-12-21"
            }
            Self::Lat => "Queensland Government / Coastal Data System / archive / 2026-12-21",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CoastalReport {
    pub station: String,
    #[serde(default)]
    pub datum: CoastalDatum,
    pub start: u64,
    pub end: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast_from: Option<u64>,
    pub samples: Vec<CoastalSample>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct CoastalSample {
    pub time: u64,
    pub observed: Option<f64>,
    pub predicted: Option<f64>,
    pub preliminary: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GridReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region_id: Option<u8>,
    pub periods: Vec<GridPeriod>,
    pub mix: Option<GridMix>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intensity_fetched: Option<u64>,
    #[serde(default)]
    pub intensity_cached: bool,
    #[serde(default)]
    pub mix_cached: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct GridPeriod {
    pub start: u64,
    pub actual: Option<u16>,
    pub forecast: Option<u16>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GridMix {
    pub start: u64,
    pub fuels: Vec<GridFuel>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GridFuel {
    pub name: String,
    pub percent: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RiverReport {
    pub site: String,
    pub start: u64,
    pub end: u64,
    pub flow: Vec<RiverSample>,
    pub height: Vec<RiverSample>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RiverSample {
    pub time: u64,
    pub value: f64,
    pub provisional: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirSample {
    pub time: u64,
    pub us_aqi: Option<u16>,
    pub pm25: Option<f64>,
    pub pm10: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirCity {
    pub name: String,
    pub current: Option<AirSample>,
    pub hourly: Vec<AirSample>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceId {
    GitHub,
    Cloudflare,
    Npm,
    Docker,
    OpenAi,
}

impl ServiceId {
    pub const DEFAULT: [Self; 5] = Self::ALL;
    pub const ALL: [Self; 5] = [
        Self::GitHub,
        Self::Cloudflare,
        Self::Npm,
        Self::Docker,
        Self::OpenAi,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::Cloudflare => "cloudflare",
            Self::Npm => "npm",
            Self::Docker => "docker",
            Self::OpenAi => "openai",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|id| key.trim().eq_ignore_ascii_case(id.key()))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::Cloudflare => "Cloudflare",
            Self::Npm => "npm",
            Self::Docker => "Docker",
            Self::OpenAi => "OpenAI",
        }
    }

    pub fn homepage(self) -> &'static str {
        match self {
            Self::GitHub => "https://www.githubstatus.com",
            Self::Cloudflare => "https://www.cloudflarestatus.com",
            Self::Npm => "https://status.npmjs.org",
            Self::Docker => "https://www.dockerstatus.com",
            Self::OpenAi => "https://status.openai.com",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeclaredStatus {
    Operational,
    Degraded,
    MajorImpact,
    Maintenance,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServiceReading {
    pub id: ServiceId,
    pub state: DeclaredStatus,
    pub description: String,
    pub checked: u64,
    pub cached: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WaveSample {
    pub time: u64,
    pub meters: f32,
    pub dom_period: Option<f32>,
    pub from_deg: Option<u16>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WaveReport {
    pub station: String,
    pub hours: [Option<WaveSample>; 24],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreasuryYield {
    pub date: String,
    /// Yields in integer basis points: 3M, 6M, 1Y, 2Y, 5Y, 10Y, 30Y.
    pub basis_points: [Option<i16>; 7],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreasuryCurve {
    pub latest: TreasuryYield,
    pub prior: Option<TreasuryYield>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReleaseReading {
    pub repo: String,
    pub tag: String,
    pub link: String,
    pub published: u64,
    pub checked: u64,
    pub cached: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReleaseRadar {
    pub repos: Vec<String>,
    pub releases: Vec<ReleaseReading>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KpPhase {
    Predicted,
    Estimated,
    Observed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct KpPeriod {
    pub start: u64,
    pub index: f64,
    pub phase: KpPhase,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SolarWindMinute {
    pub bz_nt: Option<f64>,
    pub pressure_npa: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolarWind {
    pub start: u64,
    pub minutes: Vec<SolarWindMinute>,
}

impl SolarWind {
    pub const BINS: usize = 60;

    pub fn end(&self) -> u64 {
        self.start
            .saturating_add(self.minutes.len().saturating_sub(1) as u64 * 60)
    }
}

pub const DRAP_W: usize = 90;
pub const DRAP_H: usize = 90;
pub const DRAP_BANDS: [f32; 7] = [1.8, 3.5, 7.0, 10.1, 14.0, 21.0, 28.0];

#[derive(Clone, Debug)]
pub struct DrapReport {
    pub valid: u64,
    pub cells: Vec<u16>,
    pub peak_idx: usize,
    pub coverage: [f32; 7],
    pub signature: u64,
}

impl DrapReport {
    pub fn new(valid: u64, cells: Vec<u16>) -> Self {
        let mut peak_idx = 0usize;
        let mut weighted = [0.0f64; 7];
        let mut total_w = 0.0f64;
        let mut sig = valid ^ 0x4452_4150_5633;
        for y in 0..DRAP_H {
            let lat = 89.0 - y as f64 * 2.0;
            let w = lat.to_radians().cos().max(0.0);
            total_w += w * DRAP_W as f64;
            for x in 0..DRAP_W {
                let i = y * DRAP_W + x;
                let v = cells.get(i).copied().unwrap_or(0);
                if v > cells.get(peak_idx).copied().unwrap_or(0) {
                    peak_idx = i;
                }
                sig = sig
                    .wrapping_mul(1_099_511_628_211)
                    .wrapping_add(u64::from(v));
                let mhz = f32::from(v) * 0.1;
                for (b, &band) in DRAP_BANDS.iter().enumerate() {
                    if mhz >= band {
                        weighted[b] += w;
                    }
                }
            }
        }
        let inv = if total_w > 0.0 { 100.0 / total_w } else { 0.0 };
        let coverage = std::array::from_fn(|b| (weighted[b] * inv) as f32);
        Self {
            valid,
            cells,
            peak_idx,
            coverage,
            signature: sig,
        }
    }

    pub fn peak_mhz(&self) -> f32 {
        f32::from(self.cells.get(self.peak_idx).copied().unwrap_or(0)) * 0.1
    }

    pub fn peak_location(&self) -> (f32, f32) {
        let x = self.peak_idx % DRAP_W;
        let y = self.peak_idx / DRAP_W;
        (89.0 - y as f32 * 2.0, -178.0 + x as f32 * 4.0)
    }

    pub fn sample(&self, lat: f32, lon: f32) -> f32 {
        if self.cells.len() < DRAP_W * DRAP_H {
            return 0.0;
        }
        let fy = ((89.0 - lat.clamp(-89.0, 89.0)) * 0.5).clamp(0.0, (DRAP_H - 1) as f32);
        let fx = (lon + 178.0).rem_euclid(360.0) * 0.25;
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(DRAP_H - 1);
        let x0 = (fx.floor() as usize) % DRAP_W;
        let x1 = (x0 + 1) % DRAP_W;
        let tx = fx - fx.floor();
        let ty = fy - fy.floor();
        let at = |x, y| f32::from(self.cells[y * DRAP_W + x]) * 0.1;
        let top = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
        let bot = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
        top * (1.0 - ty) + bot * ty
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExoplanetCatalog {
    pub systems: Vec<ExoplanetSystem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExoplanetSystem {
    pub name: String,
    pub distance_pc: f64,
    #[serde(default)]
    pub ra_deg: Option<f64>,
    #[serde(default)]
    pub dec_deg: Option<f64>,
    #[serde(default)]
    pub spectype: String,
    #[serde(default)]
    pub teff_k: Option<f64>,
    #[serde(default)]
    pub lum_log10: Option<f64>,
    pub planets: Vec<Exoplanet>,
}

impl ExoplanetSystem {
    pub fn habitable_zone_au(&self) -> Option<(f64, f64)> {
        let log_l = self.lum_log10?;
        if !log_l.is_finite() || !(-6.0..=3.0).contains(&log_l) {
            return None;
        }
        let lum = 10.0_f64.powf(log_l);
        let t = (self.teff_k.unwrap_or(3500.0) - 5780.0).clamp(-3200.0, 1420.0);
        let s_in = (1.107 + 1.332e-4 * t + 1.580e-8 * t * t
            - 8.308e-12 * t.powi(3)
            - 1.931e-15 * t.powi(4))
        .clamp(0.4, 2.0);
        let s_out = (0.356 + 6.171e-5 * t + 1.698e-9 * t * t
            - 3.198e-12 * t.powi(3)
            - 5.575e-16 * t.powi(4))
        .clamp(0.15, 0.8);
        Some(((lum / s_in).sqrt(), (lum / s_out).sqrt()))
    }

    pub fn xyz_pc(&self) -> Option<(f32, f32, f32)> {
        let ra = self.ra_deg?.to_radians();
        let dec = self.dec_deg?.to_radians();
        let (sd, cd) = dec.sin_cos();
        let (sr, cr) = ra.sin_cos();
        let d = self.distance_pc;
        Some(((d * cd * cr) as f32, (d * sd) as f32, (d * cd * sr) as f32))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Exoplanet {
    pub name: String,
    pub au: Option<f64>,
    pub period_days: Option<f64>,
    pub radius_earth: Option<f64>,
    #[serde(default)]
    pub mass_earth: Option<f64>,
    #[serde(default)]
    pub eccentricity: Option<f64>,
    pub equilibrium_kelvin: Option<f64>,
    pub method: String,
    pub discovered: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FireballEvent {
    pub utc: u64,
    pub location: Option<(f64, f64)>,
    pub altitude_km: Option<f64>,
    pub radiated_gj: Option<f64>,
    pub impact_kt: Option<f64>,
    pub velocity_kms: Option<f64>,
    pub vel_ecef: Option<[f64; 3]>,
}

#[derive(Clone, Debug)]
pub struct EarthContactSheet {
    pub frames: Vec<EarthExposure>,
    pub expected: usize,
}

#[derive(Clone, Debug)]
pub struct EarthExposure {
    pub taken: u64,
    pub latitude: f64,
    pub longitude: f64,
    pub spacecraft_km: f64,
    pub sun_au: Option<f64>,
    pub sev_deg: Option<f64>,
    pub lunar_km: Option<f64>,
    pub caption: String,
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
    pub fingerprint: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AuroraForecast {
    pub observed: u64,
    pub valid: u64,
    pub grid: Vec<u8>,
    pub fingerprint: u64,
    pub peaks: [u8; 2],
    pub edge: [[u8; Self::WIDTH]; 2],
    pub edge_min: [u8; 2],
    pub area_mkm2: [f32; 2],
}

impl AuroraForecast {
    pub const WIDTH: usize = 360;
    pub const HEIGHT: usize = 181;
    pub const CELLS: usize = Self::WIDTH * Self::HEIGHT;
    pub const EDGE_THRESHOLD: u8 = 10;
    pub const NO_EDGE: u8 = u8::MAX;

    pub fn new(observed: u64, valid: u64, grid: Vec<u8>) -> Self {
        assert_eq!(grid.len(), Self::CELLS, "OVATION grid must be 360x181");
        let fingerprint = aurora_fingerprint(observed, valid, &grid);
        let metrics = aurora_metrics(&grid);
        Self {
            observed,
            valid,
            grid,
            fingerprint,
            peaks: metrics.peaks,
            edge: metrics.edge,
            edge_min: metrics.edge_min,
            area_mkm2: metrics.area_mkm2,
        }
    }

    pub fn at(&self, lon: i32, lat: i32) -> f32 {
        let x = lon.rem_euclid(Self::WIDTH as i32) as usize;
        let y = (lat.clamp(-90, 90) + 90) as usize;
        self.grid.get(y * Self::WIDTH + x).copied().unwrap_or(0) as f32
    }

    pub fn sample(&self, lon: f32, lat: f32) -> f32 {
        let lon = lon.rem_euclid(Self::WIDTH as f32);
        let lat = lat.clamp(-90.0, 90.0);
        let x0 = lon.floor() as i32;
        let y0 = lat.floor() as i32;
        let tx = lon - x0 as f32;
        let ty = lat - y0 as f32;
        let a = self.at(x0, y0) * (1.0 - tx) + self.at(x0 + 1, y0) * tx;
        let b = self.at(x0, y0 + 1) * (1.0 - tx) + self.at(x0 + 1, y0 + 1) * tx;
        a * (1.0 - ty) + b * ty
    }
}

struct AuroraMetrics {
    peaks: [u8; 2],
    edge: [[u8; AuroraForecast::WIDTH]; 2],
    edge_min: [u8; 2],
    area_mkm2: [f32; 2],
}

fn fnv1a_extend(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn aurora_fingerprint(observed: u64, valid: u64, grid: &[u8]) -> u64 {
    let hash = fnv1a_extend(0xcbf2_9ce4_8422_2325_u64, &observed.to_le_bytes());
    let hash = fnv1a_extend(hash, &valid.to_le_bytes());
    fnv1a_extend(hash, grid)
}

fn aurora_metrics(grid: &[u8]) -> AuroraMetrics {
    let mut peaks = [0u8; 2];
    let mut edge = [[AuroraForecast::NO_EDGE; AuroraForecast::WIDTH]; 2];
    let mut area = [0.0f64; 2];
    let unit_mkm2 = (crate::orbit::EARTH_KM * std::f64::consts::PI / 180.0).powi(2) * 1e-6;
    for (y, row) in grid.chunks(AuroraForecast::WIDTH).enumerate() {
        let lat = y as i32 - 90;
        let hemi = usize::from(lat < 0);
        let abs_lat = lat.unsigned_abs() as u8;
        let cell_area = unit_mkm2 * f64::from(lat).to_radians().cos().max(0.0);
        for (lon, &val) in row.iter().enumerate() {
            peaks[hemi] = peaks[hemi].max(val);
            if val >= AuroraForecast::EDGE_THRESHOLD {
                edge[hemi][lon] = edge[hemi][lon].min(abs_lat);
                area[hemi] += cell_area;
            }
        }
    }
    let no_edge = AuroraForecast::NO_EDGE;
    let edge_min = edge.map(|row| row.into_iter().min().unwrap_or(no_edge));
    AuroraMetrics {
        peaks,
        edge,
        edge_min,
        area_mkm2: [area[0] as f32, area[1] as f32],
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TimeSeries {
    pub name: String,
    pub unit: String,
    pub values: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub source_key: String,
    pub source_label: String,
    pub observed_unix: u64,
    pub summary: Vec<String>,
    pub series: Vec<TimeSeries>,
}
