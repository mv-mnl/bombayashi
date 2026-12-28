//! Composite normalized snapshot and extensible observatory payload owned by WorldData.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use worlddata_model::*;

/// Extensible typed report payload for next-generation observatories and local
/// collectors, keeping `Snapshot::has_observations` flat (`CCN <= 10`).
#[derive(Clone, Debug)]
pub enum ExtPayload {
    Empty,
    Sockets(Arc<crate::providers::sockets::SocketSnapshot>),
    NetRecon(Arc<crate::providers::net_recon::NetReconReport>),
    PodForge(Arc<crate::providers::containers::PodForgeSnapshot>),
    LanReef(Arc<crate::providers::lan::LanSnapshot>),
    TraceLab(Arc<crate::providers::trace_lab::TraceLabSnapshot>),
    LogRadar(Arc<crate::providers::log_radar::LogRadarSnapshot>),
    BgpStorm(Arc<crate::providers::bgp::BgpStormSnapshot>),
    PatchGravity(Arc<crate::providers::kev::PatchGravitySnapshot>),
    TorMesh(Arc<crate::providers::tor_mesh::TorMeshSnapshot>),
    CtFrontier(Arc<crate::providers::ct_logs::CtFrontierSnapshot>),
    Mempool(Arc<crate::providers::mempool::MempoolSnapshot>),
    Ooni(Arc<crate::providers::ooni::OoniSnapshot>),
    ClockOrrery(Arc<crate::providers::clock_orrery::ClockOrrerySnapshot>),
    Cosmic(Arc<crate::providers::cosmic::CosmicSnapshot>),
    Harbor(Arc<crate::providers::harbor::HarborSnapshot>),
    OceanCargo(Arc<crate::providers::ocean_ais::OceanSnapshot>),
    Gamma(Arc<crate::providers::gamma::GammaSnapshot>),
    RfFoundry(Arc<crate::providers::rf_sdr::RfFoundrySnapshot>),
    Dsn(Arc<crate::providers::dsn::DsnSnapshot>),
    Fleet(Arc<crate::providers::fleet::FleetSnapshot>),
    Whodis(Arc<crate::providers::whodis::WhodisDossier>),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub source: String,
    pub observed: u64,
    pub fetched: u64,
    pub lines: Vec<String>,
    pub points: Vec<Point>,
    pub values: Vec<f64>,
    #[serde(default)]
    pub histories: BTreeMap<String, Vec<f64>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weather: Vec<CityWeather>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threats: Option<Arc<ThreatReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seismic: Option<Arc<SeismicReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar: Option<Arc<RadarReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coastal: Option<Arc<CoastalReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Arc<GridReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub river: Option<Arc<RiverReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air: Option<Arc<Vec<AirCity>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_status: Option<Arc<Vec<ServiceReading>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_status_targets: Option<Arc<Vec<ServiceId>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave: Option<Arc<WaveReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treasury: Option<Arc<TreasuryCurve>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_radar: Option<Arc<ReleaseRadar>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solar_kp: Option<Arc<Vec<KpPeriod>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solar_wind: Option<Arc<SolarWind>>,
    #[serde(skip)]
    pub aurora: Option<Arc<AuroraForecast>>,
    #[serde(skip)]
    pub earth_epic: Option<Arc<EarthContactSheet>>,
    #[serde(skip)]
    pub drap: Option<Arc<DrapReport>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fireballs: Option<Arc<Vec<FireballEvent>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exoplanets: Option<Arc<ExoplanetCatalog>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flyby: Option<Arc<crate::providers::FlybyCatalog>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnetometer: Option<Arc<crate::providers::MagnetometerArray>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earth_rotation: Option<Arc<[crate::providers::EarthRotationDay]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dart: Option<Arc<crate::providers::DartArray>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sounding: Option<Arc<crate::providers::SoundingCatalog>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drifters: Option<Arc<crate::providers::DrifterArray>>,
    #[serde(skip)]
    pub ext: Option<Arc<ExtPayload>>,
    #[serde(skip)]
    pub host: Option<Arc<crate::metrics::Host>>,
    pub error: Option<String>,
}

/// Read-only snapshots available to any downstream presentation layer.
pub trait SnapshotLookup {
    fn get(&self, key: &str) -> Option<&Snapshot>;
    fn visit(&self, visitor: &mut dyn FnMut(&str, &Snapshot));
}

impl SnapshotLookup for BTreeMap<String, Snapshot> {
    fn get(&self, key: &str) -> Option<&Snapshot> {
        BTreeMap::get(self, key)
    }
    fn visit(&self, visitor: &mut dyn FnMut(&str, &Snapshot)) {
        for (key, snapshot) in self {
            visitor(key, snapshot);
        }
    }
}

impl Snapshot {
    pub fn has_observations(&self) -> bool {
        self.has_surface_observations()
            || self.has_report_observations()
            || self.has_system_series()
    }

    fn has_surface_observations(&self) -> bool {
        !self.lines.is_empty()
            || !self.points.is_empty()
            || self.host.is_some()
            || !self.weather.is_empty()
            || !self.histories.is_empty()
    }

    fn has_report_observations(&self) -> bool {
        self.has_geo_reports()
            || self.has_infra_reports()
            || self.has_space_reports()
            || self.has_geospace_reports()
            || self.ext.is_some()
    }

    fn has_space_reports(&self) -> bool {
        self.aurora.is_some()
            || self.earth_epic.is_some()
            || self.drap.is_some()
            || self.fireballs.is_some()
            || self.exoplanets.is_some()
    }

    fn has_geospace_reports(&self) -> bool {
        self.flyby.is_some()
            || self.magnetometer.is_some()
            || self.earth_rotation.is_some()
            || self.dart.is_some()
            || self.sounding.is_some()
            || self.drifters.is_some()
    }

    fn has_geo_reports(&self) -> bool {
        self.threats.is_some()
            || self.seismic.is_some()
            || self.radar.is_some()
            || self.coastal.is_some()
            || self.grid.is_some()
            || self.river.is_some()
    }

    fn has_infra_reports(&self) -> bool {
        self.air.is_some()
            || self.service_status.is_some()
            || self.wave.is_some()
            || self.treasury.is_some()
            || self.release_radar.is_some()
            || self.solar_kp.is_some()
            || self.solar_wind.is_some()
    }

    fn has_system_series(&self) -> bool {
        self.id == "system" && !self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_coastal_cache_has_no_forecast_boundary() {
        let report: CoastalReport =
            serde_json::from_str(r#"{"station":"San Francisco","start":0,"end":360,"samples":[]}"#)
                .unwrap();
        assert_eq!(report.forecast_from, None);
        assert_eq!(report.end, 360);
    }

    #[test]
    fn previous_cache_still_opens_with_position_only_records() {
        let raw = r#"{"id":"satellites","source":"CelesTrak","observed":1,"fetched":2,"lines":["1 OBJECT"],"points":[{"lat":1,"lon":2,"label":"ISS","value":400}],"values":[],"error":null}"#;
        let s: Snapshot = serde_json::from_str(raw).unwrap();
        assert_eq!(s.points[0].label, "ISS");
        assert!(s.points[0].orbit.is_none());
        assert!(s.weather.is_empty() && s.threats.is_none());
    }

    #[test]
    fn typed_observations_count_as_live_data() {
        let weather = Snapshot {
            weather: vec![CityWeather::default()],
            ..Snapshot::default()
        };
        let threats = Snapshot {
            threats: Some(Arc::new(ThreatReport::default())),
            ..Snapshot::default()
        };
        let mut histories = Snapshot::default();
        histories.histories.insert("kp".into(), vec![4.0]);
        assert!(weather.has_observations());
        assert!(threats.has_observations());
        assert!(histories.has_observations());
        assert!(!Snapshot::default().has_observations());
    }

    #[test]
    fn aurora_forecast_derives_metrics_wraps_lon_and_skips_serde() {
        let mut grid = vec![0u8; AuroraForecast::CELLS];
        let idx = |lon: usize, lat: i32| (lat + 90) as usize * AuroraForecast::WIDTH + lon;
        grid[idx(10, 50)] = 9;
        grid[idx(0, 60)] = 20;
        grid[idx(0, 70)] = 40;
        grid[idx(359, 60)] = 30;
        grid[idx(120, -65)] = 55;

        let forecast = AuroraForecast::new(1_700_000_000, 1_700_003_600, grid.clone());
        assert_eq!(forecast.peaks, [40, 55]);
        assert_eq!(forecast.edge[0][10], AuroraForecast::NO_EDGE);
        assert_eq!(forecast.edge[0][0], 60);
        assert_eq!(forecast.edge[0][359], 60);
        assert_eq!(forecast.edge[1][120], 65);
        assert_eq!(forecast.edge_min, [60, 65]);

        let unit = (crate::orbit::EARTH_KM * std::f64::consts::PI / 180.0).powi(2) * 1e-6;
        let cos_deg = |deg: f64| deg.to_radians().cos();
        let expected_n = (unit * (2.0 * cos_deg(60.0) + cos_deg(70.0))) as f32;
        let expected_s = (unit * cos_deg(65.0)) as f32;
        assert!((forecast.area_mkm2[0] - expected_n).abs() < 1e-5);
        assert!((forecast.area_mkm2[1] - expected_s).abs() < 1e-5);

        assert_eq!(forecast.at(-1, 60), 30.0);
        assert_eq!(forecast.at(360, 60), 20.0);
        assert_eq!(forecast.at(0, 120), 0.0);
        assert_eq!(forecast.sample(-0.5, 60.0), 25.0);
        assert_eq!(forecast.sample(359.5, 60.0), 25.0);
        assert_eq!(forecast.sample(120.0, -95.0), 0.0);

        let same = AuroraForecast::new(1_700_000_000, 1_700_003_600, grid.clone());
        assert_eq!(forecast.fingerprint, same.fingerprint);
        let shifted = AuroraForecast::new(1_700_000_000, 1_700_003_660, grid);
        assert_ne!(forecast.fingerprint, shifted.fingerprint);

        let snap = Snapshot {
            aurora: Some(Arc::new(forecast)),
            ..Snapshot::default()
        };
        assert!(snap.has_observations());
        let json = serde_json::to_string(&snap).unwrap();
        assert!(!json.contains("aurora"));
        let decoded: Snapshot = serde_json::from_str(&json).unwrap();
        assert!(decoded.aurora.is_none());
    }
}
