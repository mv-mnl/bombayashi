//! Application-independent normalized data models, orbital mechanics,
//! geographic place types, provider config primitives, and zlib codecs.

pub mod astro;
pub mod codec;
pub mod config;
pub mod orbit;
pub mod place;
pub mod snapshot;

pub use config::{
    COASTAL_DEFAULT_STATION, City, CustomEndpoints, FeedProfile, GeoCity, RELEASE_DEFAULT_REPOS,
    RELEASE_MAX_REPOS, RIVER_DEFAULT_STATION, SourceConfig, WAVE_DEFAULT_STATION, npm_release_name,
    pypi_release_name, release_repositories, status_targets, valid_custom_endpoint,
    valid_release_repo, valid_release_target, valid_wave_station,
};
pub use place::{Place, distance_km};
pub use snapshot::{
    AirCity, AirSample, Aircraft, AuroraForecast, CityWeather, CoastalDatum, CoastalReport,
    CoastalSample, Cyclone, DRAP_BANDS, DRAP_H, DRAP_W, DeclaredStatus, DrapReport,
    EarthContactSheet, EarthExposure, Exoplanet, ExoplanetCatalog, ExoplanetSystem, FireballEvent,
    ForecastDay, ForecastHour, GridFuel, GridMix, GridPeriod, GridReport, Indicators, KpPeriod,
    KpPhase, Mode, Observation, Orbit, Point, RadarReport, ReleaseRadar, ReleaseReading,
    ReportedSource, RiverReport, RiverSample, SeismicCoverage, SeismicEvent, SeismicKind,
    SeismicReport, ServiceId, ServiceReading, SkyHour, SolarWind, SolarWindMinute, StormPoint,
    ThreatIp, ThreatReport, TimeSeries, TreasuryCurve, TreasuryYield, WaveReport, WaveSample,
    mix64, now, now_unix, sanitize,
};
