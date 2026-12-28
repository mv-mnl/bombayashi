//! Complete app-independent provider suite owned by WorldData (`MIT OR Apache-2.0`).

pub mod air;
pub mod aurora;
pub mod baltic_ais;
pub mod bgp;
pub mod clock_orrery;
pub mod close_approaches;
pub mod coastal;
pub mod containers;
pub mod cosmic;
pub mod ct_logs;
pub mod dart;
pub mod drap;
pub mod drifters;
pub mod dsn;
pub mod earth_epic;
pub mod earth_rotation;
pub mod exoplanets;
pub mod fireballs;
pub mod fleet;
pub mod flights;
pub mod gamma;
pub mod grid;
pub mod harbor;
pub mod http;
pub mod kev;
pub mod lan;
pub mod log_radar;
pub mod magnetometer;
pub mod mempool;
pub mod net_recon;
pub mod ocean_ais;
pub mod ooni;
pub mod radar;
pub mod releases;
pub mod rf_sdr;
pub mod river;
pub mod satellites;
pub mod seismology;
pub mod service_status;
pub mod sockets;
pub mod solar;
pub mod sounding;
pub mod stocks;
pub mod threats;
pub mod tor_mesh;
pub mod trace_lab;
pub mod treasury;
pub mod wave;
pub mod weather;
pub mod whodis;

pub use close_approaches::{
    AU_KM as FLYBY_AU_KM, Approach as FlybyApproach, Catalog as FlybyCatalog, demo as demo_flyby,
    reference as flyby_reference,
};
pub use dart::{
    Array as DartArray, Buoy as DartBuoy, Sample as DartSample, demo as demo_dart,
    reference_tohoku as dart_reference_tohoku,
};
pub use drap::demo as demo_drap;
pub use drifters::{
    DrifterArray, DrifterTrack, Fix as DrifterFix, SwarmFix as DrifterSwarmFix,
    demo as demo_drifters, reference_atlantic_2012 as drifters_reference_2012,
};
pub use earth_epic::demo as demo_earth_epic;
pub use earth_rotation::{
    Day as EarthRotationDay, Status as EarthRotationStatus, demo_snapshot as demo_earth_rotation,
};
pub use exoplanets::demo as demo_exoplanets;
pub use fireballs::demo as demo_fireballs;
pub use flights::lookup_flight;
pub use grid::PERIOD as GRID_PERIOD;
pub use magnetometer::{
    Array as MagnetometerArray, Station as MagnetometerStation, demo_snapshot as demo_magnetometer,
};
pub use sounding::{
    Catalog as SoundingCatalog, Level as SoundingLevel, Sounding, demo as demo_sounding,
    reference_heat_dome as sounding_reference_heat_dome,
};

use crate::model::{GridFuel, GridMix, GridPeriod, GridReport, Snapshot, now};
use std::sync::Arc;

pub struct Acquired {
    pub snapshot: Snapshot,
    pub satellite_json: Option<String>,
    pub min_delay: Option<u64>,
    pub retry_after: Option<u64>,
}

impl Acquired {
    pub fn respecting_retry_after(mut self, delay: Option<u64>) -> Self {
        self.retry_after = delay;
        self
    }
}

#[derive(Debug)]
pub struct FeedError {
    pub message: String,
    pub retry_after: Option<u64>,
}

impl FeedError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry_after: None,
        }
    }
}

impl std::fmt::Display for FeedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FeedError {}

/// Match an Open-Meteo batch to requested locations without relying on response order.
pub fn indexed_locations<T>(
    rows: Vec<T>,
    count: usize,
    index: impl Fn(&T) -> Option<usize>,
) -> Result<Vec<Option<T>>, FeedError> {
    let mut locations: Vec<Option<T>> = (0..count).map(|_| None).collect();
    for row in rows {
        let slot = index(&row)
            .and_then(|i| locations.get_mut(i))
            .filter(|slot| slot.is_none())
            .ok_or_else(|| FeedError::new("Unexpected Open-Meteo location index"))?;
        *slot = Some(row);
    }
    Ok(locations)
}

pub struct FeedPair<L, R> {
    pub left: Option<L>,
    pub right: Option<R>,
    pub retry_after: Option<u64>,
}

/// Fetch related products at one origin. Do not make the second request after throttling.
pub fn fetch_pair<L, R>(
    left: impl FnOnce() -> Result<L, FeedError>,
    right: impl FnOnce() -> Result<R, FeedError>,
) -> Result<FeedPair<L, R>, FeedError> {
    let left = match left() {
        Err(err) if err.retry_after.is_some() => return Err(err),
        result => result,
    };
    match (left, right()) {
        (Ok(left), Ok(right)) => Ok(FeedPair {
            left: Some(left),
            right: Some(right),
            retry_after: None,
        }),
        (Ok(left), Err(err)) => Ok(FeedPair {
            left: Some(left),
            right: None,
            retry_after: err.retry_after,
        }),
        (Err(_), Ok(right)) => Ok(FeedPair {
            left: None,
            right: Some(right),
            retry_after: None,
        }),
        (Err(_), Err(err)) if err.retry_after.is_some() => Err(err),
        (Err(err), Err(_)) => Err(err),
    }
}

pub fn get(
    agent: &ureq::Agent,
    url: &str,
    limit: usize,
) -> Result<(String, Option<u64>, Option<u64>), FeedError> {
    let response = agent
        .get(url)
        .config()
        .http_status_as_error(false)
        .build()
        .call()
        .map_err(|error| http_error(error, None))?;
    finish_response(response, limit)
}

pub fn post(
    agent: &ureq::Agent,
    url: &str,
    content_type: &str,
    body: impl ureq::AsSendBody,
    limit: usize,
) -> Result<(String, Option<u64>, Option<u64>), FeedError> {
    let response = agent
        .post(url)
        .header("Content-Type", content_type)
        .config()
        .http_status_as_error(false)
        .build()
        .send(body)
        .map_err(|error| http_error(error, None))?;
    finish_response(response, limit)
}

pub fn finish_response(
    mut response: ureq::http::Response<ureq::Body>,
    limit: usize,
) -> Result<(String, Option<u64>, Option<u64>), FeedError> {
    if response.status().is_client_error() || response.status().is_server_error() {
        return Err(response_error(&response));
    }
    let remaining = header_number(&response, "x-rate-limit-remaining");
    let retry = retry_after(&response);
    let body = response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_string()
        .map_err(|e| FeedError::new(e.to_string()))?;
    Ok((body, remaining, retry))
}

pub fn response_error(response: &ureq::http::Response<ureq::Body>) -> FeedError {
    http_error(
        ureq::Error::StatusCode(response.status().as_u16()),
        retry_after(response),
    )
}

pub fn retry_after(response: &ureq::http::Response<ureq::Body>) -> Option<u64> {
    header_number(response, "retry-after")
        .or_else(|| header_number(response, "x-rate-limit-retry-after-seconds"))
        .or_else(|| retry_after_date(response))
}

fn retry_after_date(response: &ureq::http::Response<ureq::Body>) -> Option<u64> {
    let value = response.headers().get("retry-after")?.to_str().ok()?;
    let date = sgp4::chrono::DateTime::parse_from_str(value, "%a, %d %b %Y %H:%M:%S GMT").ok()?;
    let delay = date.timestamp() - now() as i64;
    (delay > 0).then_some(delay as u64)
}

pub fn header_number(response: &ureq::http::Response<ureq::Body>, name: &str) -> Option<u64> {
    response.headers().get(name)?.to_str().ok()?.parse().ok()
}

pub fn http_error(error: ureq::Error, retry_after: Option<u64>) -> FeedError {
    match error {
        ureq::Error::StatusCode(429) => FeedError {
            message: "rate limit reached".into(),
            retry_after: Some(retry_after.unwrap_or(3600)),
        },
        ureq::Error::StatusCode(503) => FeedError {
            message: "HTTP status 503".into(),
            retry_after,
        },
        ureq::Error::StatusCode(401) => FeedError::new("authentication expired or rejected"),
        ureq::Error::StatusCode(code) => FeedError::new(format!("HTTP status {code}")),
        ureq::Error::Timeout(kind) => FeedError::new(format!("request timed out: {kind:?}")),
        ureq::Error::HostNotFound => FeedError::new("provider hostname not found"),
        ureq::Error::Tls(_) => FeedError::new("TLS connection failed"),
        _ => FeedError::new("network request failed"),
    }
}

pub fn snapshot(id: &str, source: &str, observed: u64) -> Snapshot {
    Snapshot {
        id: id.into(),
        source: source.into(),
        observed,
        fetched: now(),
        ..Snapshot::default()
    }
}

pub fn acquired(snapshot: Snapshot) -> Acquired {
    Acquired {
        snapshot,
        satellite_json: None,
        min_delay: None,
        retry_after: None,
    }
}

/// Deterministic national GB carbon-intensity & fuel-mix demo curve shared by
/// regional Grid Pulse tests and presentation layers.
pub fn grid_demo(snap: &mut Snapshot) {
    const START: u64 = 1_791_072_000 / GRID_PERIOD * GRID_PERIOD;
    let periods = (0..96)
        .map(|i| GridPeriod {
            start: START + i * GRID_PERIOD,
            actual: (i == 0).then_some(143),
            forecast: Some(
                (111.0 + 52.0 * (i as f64 / 7.5).cos() + 21.0 * (i as f64 / 3.0).sin()) as u16,
            ),
        })
        .collect();
    let fuels = [
        ("wind", 41.0),
        ("gas", 22.0),
        ("nuclear", 16.0),
        ("imports", 11.0),
        ("hydro", 6.0),
        ("solar", 4.0),
    ]
    .into_iter()
    .map(|(name, percent)| GridFuel {
        name: name.into(),
        percent,
    })
    .collect();
    snap.grid = Some(Arc::new(GridReport {
        periods,
        mix: Some(GridMix {
            start: START,
            fuels,
        }),
        ..GridReport::default()
    }));
}

#[cfg(test)]
pub mod tests {
    use std::net::{TcpListener, TcpStream};
    use std::thread;
    use std::time::{Duration, Instant};

    pub fn accept_deadline(server: TcpListener) -> Option<TcpStream> {
        server.set_nonblocking(true).ok()?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            match server.accept() {
                Ok((stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    return Some(stream);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(_) => return None,
            }
        }
        None
    }
}
