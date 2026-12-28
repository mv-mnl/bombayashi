//! Standalone application-independent registry covering all 50 live, hybrid,
//! and local-collector providers in `worlddata-sources`.
//!
//! Any Rust application (CyberCenter, WorldCenter, CLI, backend service) can
//! resolve and execute sources strictly by canonical WorldData channel key,
//! with optional runtime `commercial_only` policy enforcement.
use crate::{
    AcquiredData, DataSource, FetchContext, SourceError, SourcePayload,
    model::{ExtPayload, now},
    providers::{self, Acquired, FeedError, acquired, snapshot},
};
use std::collections::BTreeMap;
use std::sync::Arc;

type FetchFn = fn(&ureq::Agent, &FetchContext) -> Result<Acquired, FeedError>;

struct FnSource {
    key: &'static str,
    run: FetchFn,
}

impl DataSource for FnSource {
    fn key(&self) -> &'static str {
        self.key
    }

    fn fetch_with(
        &self,
        agent: &ureq::Agent,
        ctx: &FetchContext,
    ) -> Result<AcquiredData, SourceError> {
        let acq = (self.run)(agent, ctx)?;
        Ok(AcquiredData {
            source_key: self.key,
            source_label: worlddata_catalog::channel_by_key(self.key).map_or(self.key, |m| m.title),
            observed_unix: acq.snapshot.observed,
            lines: acq.snapshot.lines.clone(),
            payload: SourcePayload::Snapshot(Box::new(acq.snapshot)),
            retry_after: acq.retry_after,
        })
    }
}

fn ext_acquired(id: &str, source: &str, observed: u64, payload: ExtPayload) -> Acquired {
    let mut snap = snapshot(id, source, observed);
    snap.ext = Some(Arc::new(payload));
    acquired(snap)
}

fn run_ocean_cargo(agent: &ureq::Agent, ctx: &FetchContext) -> Result<Acquired, FeedError> {
    let time = now();
    if ctx.place == 0
        && let Some(live) = providers::baltic_ais::fetch(agent)
    {
        return Ok(ext_acquired(
            "baltic_ais",
            providers::baltic_ais::SOURCE,
            time,
            ExtPayload::OceanCargo(Arc::new(live)),
        ));
    }
    let live = providers::ocean_ais::fetch(agent, time as i64)
        .ok_or_else(|| FeedError::new("Kystverket AIS unavailable"))?;
    Ok(ext_acquired(
        "ocean_ais",
        providers::ocean_ais::SOURCE,
        time,
        ExtPayload::OceanCargo(Arc::new(live)),
    ))
}

fn run_gamma(agent: &ureq::Agent, ctx: &FetchContext) -> Result<Acquired, FeedError> {
    let data = providers::gamma::fetch_live(agent, ctx.place)
        .ok_or_else(|| FeedError::new("Hourly gamma observations unavailable"))?;
    let source = if ctx.place == providers::gamma::HK {
        "HKO / provisional 1h gamma"
    } else {
        "BfS ODL / 1h gamma"
    };
    let observed = data.last_observed();
    Ok(ext_acquired(
        "gamma_lab",
        source,
        observed,
        ExtPayload::Gamma(Arc::new(data)),
    ))
}

fn effective_config(ctx: &FetchContext) -> crate::config::Config {
    let mut cfg = ctx.config.clone();
    if ctx.commercial_only {
        cfg.profile = crate::config::FeedProfile::Commercial;
    }
    cfg
}

fn run_flights(agent: &ureq::Agent, ctx: &FetchContext) -> Result<Acquired, FeedError> {
    let cfg = effective_config(ctx);
    let creds = ctx
        .opensky_credentials
        .as_ref()
        .map(|(id, secret)| (id.as_str(), secret.as_str()));
    let observer = cfg.cities.first().map(|c| (c.lat, c.lon));
    providers::flights::fetch_for(
        agent,
        creds,
        observer,
        cfg.profile,
        cfg.endpoints.flights.as_deref(),
    )
}

const BUILTIN_TABLE: &[(&str, FetchFn)] = &[
    // Flagship & live network feeds
    ("stocks", |a, c| {
        let cfg = effective_config(c);
        providers::stocks::fetch(a, &cfg, c.finnhub_token.as_deref())
    }),
    ("satellites", |a, c| {
        providers::satellites::fetch(a, &c.config)
    }),
    ("flights", run_flights),
    ("weather", |a, c| {
        let cfg = effective_config(c);
        providers::weather::fetch(a, &cfg)
    }),
    ("weather_radar", |a, c| {
        let cfg = effective_config(c);
        providers::radar::fetch_for(a, cfg.profile)
    }),
    ("threats", |a, _| providers::threats::fetch(a)),
    ("global_threats", |a, _| providers::threats::fetch(a)),
    ("seismology", |a, _| providers::seismology::fetch(a)),
    ("solar", |a, _| providers::solar::fetch(a)),
    ("auroral_oval", |a, _| providers::aurora::fetch(a)),
    ("radio_absorption", |a, _| providers::drap::fetch(a)),
    ("earth_contact_sheet", |a, _| {
        providers::earth_epic::fetch(a)
    }),
    ("earth_rotation", |a, _| providers::earth_rotation::fetch(a)),
    ("exoplanet_atlas", |a, _| providers::exoplanets::fetch(a)),
    ("fireball_archive", |a, _| providers::fireballs::fetch(a)),
    ("flyby_desk", |a, _| providers::close_approaches::fetch(a)),
    ("magnetometer", |a, c| {
        providers::magnetometer::fetch_at(a, c.place)
    }),
    ("dart_tsunami", |a, c| {
        providers::dart::fetch_at(a, c.place).map(|arr| {
            let mut s = snapshot("dart", "NOAA NDBC DART", now());
            s.dart = Some(arr);
            acquired(s)
        })
    }),
    ("sounding_desk", |a, c| {
        providers::sounding::fetch_at(a, c.place).map(|cat| {
            let mut s = snapshot("sounding", "IEM RAOB 00Z/12Z", now());
            s.sounding = Some(cat);
            acquired(s)
        })
    }),
    ("ocean_drifters", |a, _| {
        providers::drifters::fetch(a).map(|arr| {
            let mut s = snapshot("drifters", "NOAA AOML GDP SBD", now());
            s.drifters = Some(arr);
            acquired(s)
        })
    }),
    ("coastal", |a, c| {
        providers::coastal::fetch(a, providers::coastal::station(&c.config))
    }),
    ("grid_pulse", |a, c| providers::grid::fetch_at(a, c.place)),
    ("river_gauge", |a, c| {
        providers::river::fetch(a, providers::river::station(&c.config))
    }),
    ("air_quality", |a, c| {
        let cfg = effective_config(c);
        let cities = if cfg.air_cities.is_empty() {
            &cfg.cities
        } else {
            &cfg.air_cities
        };
        providers::air::fetch_for(a, cities, cfg.profile, cfg.endpoints.air_quality.as_deref())
    }),
    ("status_deck", |a, c| {
        providers::service_status::fetch(a, &c.config)
    }),
    ("wave_watch", |a, c| {
        providers::wave::fetch(a, providers::wave::station(&c.config))
    }),
    ("yield_curve", |a, _| providers::treasury::fetch(a)),
    ("release_radar", |a, c| {
        providers::releases::fetch(a, &c.config)
    }),
    ("probe", |a, c| {
        crate::probe::fetch(a, &c.probe)
            .map(acquired)
            .map_err(FeedError::new)
    }),
    // Extended maritime, radiation, space, security & local-collector feeds
    ("harbor_clockwork", |a, c| {
        let capture = providers::harbor::fetch_live_at(a, c.place);
        Ok(ext_acquired(
            "harbor",
            providers::harbor::source_at(c.place),
            now(),
            ExtPayload::Harbor(Arc::new(capture)),
        ))
    }),
    ("ocean_cargo", run_ocean_cargo),
    ("gamma_lab", run_gamma),
    ("bgp_storm", |a, _| {
        Ok(ext_acquired(
            "bgp_storm",
            "RIPEstat BGP+RPKI + IODA v2",
            now(),
            ExtPayload::BgpStorm(Arc::new(providers::bgp::fetch_live(a))),
        ))
    }),
    ("patch_gravity", |a, _| {
        Ok(ext_acquired(
            "patch_gravity",
            "CISA KEV + FIRST EPSS",
            now(),
            ExtPayload::PatchGravity(Arc::new(providers::kev::fetch_live(a))),
        ))
    }),
    ("tor_mesh", |a, _| {
        Ok(ext_acquired(
            "tor_mesh",
            "TOR PROJECT ONIONOO",
            now(),
            ExtPayload::TorMesh(Arc::new(providers::tor_mesh::fetch_live(a))),
        ))
    }),
    ("ct_frontier", |a, _| {
        Ok(ext_acquired(
            "ct_frontier",
            "RFC 6962 CT LOGS + DER WATCH",
            now(),
            ExtPayload::CtFrontier(Arc::new(providers::ct_logs::fetch_live(a))),
        ))
    }),
    ("mempool_quarry", |a, _| {
        Ok(ext_acquired(
            "mempool",
            "MEMPOOL.SPACE FEE STRATA",
            now(),
            ExtPayload::Mempool(Arc::new(providers::mempool::fetch_live(a))),
        ))
    }),
    ("ooni_pressure", |a, _| {
        Ok(ext_acquired(
            "ooni_pressure",
            "OONI EXPLORER AGGREGATION",
            now(),
            ExtPayload::Ooni(Arc::new(providers::ooni::fetch_live(a))),
        ))
    }),
    ("clock_orrery", |_, _| {
        Ok(ext_acquired(
            "clock_orrery",
            "RFC 5905 UDP/123 SNTP + 13-ROOTS",
            now(),
            ExtPayload::ClockOrrery(Arc::new(providers::clock_orrery::probe_live())),
        ))
    }),
    ("cosmic_impact", |a, _| {
        Ok(ext_acquired(
            "cosmic_impact",
            "NMDB OULU + PIERRE AUGER",
            now(),
            ExtPayload::Cosmic(Arc::new(providers::cosmic::fetch_live(a))),
        ))
    }),
    ("dsn_now", |a, _| {
        Ok(ext_acquired(
            "dsn_now",
            "NASA JPL DEEP SPACE NETWORK",
            now(),
            ExtPayload::Dsn(Arc::new(providers::dsn::fetch_live(a))),
        ))
    }),
    ("whodis", |_, _| {
        Ok(ext_acquired(
            "whodis",
            "WHODIS v2 + RDAP / DNS / TLS",
            now(),
            ExtPayload::Whodis(Arc::new(providers::whodis::fetch_initial())),
        ))
    }),
    ("path_prism", |_, c| {
        Ok(ext_acquired(
            "net_recon",
            "RFC 1035 UDP/53 + TCP PROBE",
            now(),
            ExtPayload::NetRecon(Arc::new(providers::net_recon::probe_live(&c.probe_host))),
        ))
    }),
    // Local host / hardware / kernel collectors
    ("socket_matrix", |_, _| {
        Ok(ext_acquired(
            "sockets",
            "KERNEL /proc/net + FD SPINE",
            now(),
            ExtPayload::Sockets(Arc::new(providers::sockets::collect_live())),
        ))
    }),
    ("pod_forge", |_, _| {
        Ok(ext_acquired(
            "pod_forge",
            "DOCKER / PODMAN / CGROUP v2 PSI",
            now(),
            ExtPayload::PodForge(Arc::new(providers::containers::collect_live())),
        ))
    }),
    ("lan_reef", |_, _| {
        Ok(ext_acquired(
            "lan_reef",
            "KERNEL ARP/NDP NEIGHBOR TABLE",
            now(),
            ExtPayload::LanReef(Arc::new(providers::lan::collect_live())),
        ))
    }),
    ("trace_lab", |_, _| {
        Ok(ext_acquired(
            "trace_lab",
            "OTLP SPAN + /proc/locks ENGINE",
            now(),
            ExtPayload::TraceLab(Arc::new(providers::trace_lab::collect_live())),
        ))
    }),
    ("log_radar", |_, _| {
        Ok(ext_acquired(
            "log_radar",
            "MULTI-STREAM LOG BURST RADAR",
            now(),
            ExtPayload::LogRadar(Arc::new(providers::log_radar::collect_live())),
        ))
    }),
    ("rf_foundry", |_, _| {
        Ok(ext_acquired(
            "rf_foundry",
            "SDR rtl_tcp / WIDEBAND I/Q",
            now(),
            ExtPayload::RfFoundry(Arc::new(providers::rf_sdr::collect_live())),
        ))
    }),
    ("fleet_rack", |_, _| {
        Ok(ext_acquired(
            "fleet_rack",
            "AGENTLESS FLEET NDJSON RACK",
            now(),
            ExtPayload::Fleet(Arc::new(providers::fleet::collect_live())),
        ))
    }),
];

pub struct SourceRegistry {
    sources: BTreeMap<&'static str, Box<dyn DataSource>>,
}

impl Default for SourceRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

impl SourceRegistry {
    pub fn builtin() -> Self {
        let mut reg = Self {
            sources: BTreeMap::new(),
        };
        for &(key, run) in BUILTIN_TABLE {
            reg.register(Box::new(FnSource { key, run }));
        }
        reg
    }

    pub fn register(&mut self, source: Box<dyn DataSource>) {
        self.sources.insert(source.key(), source);
    }

    pub fn get(&self, key: &str) -> Option<&dyn DataSource> {
        self.sources.get(key).map(Box::as_ref)
    }

    pub fn keys(&self) -> Vec<&'static str> {
        self.sources.keys().copied().collect()
    }

    /// Filter registered standalone sources down to commercial-ready open providers.
    pub fn commercial_keys(&self) -> Vec<&'static str> {
        self.sources
            .values()
            .filter(|s| s.meta().is_some_and(|m| m.is_commercial_ready()))
            .map(|s| s.key())
            .collect()
    }

    /// Resolve and execute a registered source by canonical catalog key.
    /// When `ctx.commercial_only` (or `FeedProfile::Commercial`) is active,
    /// `weather` and `weather_radar` route to MET Norway / NOAA IEM NEXRAD,
    /// while key/endpoint-gated feeds (`air_quality`, `flights`, `stocks`)
    /// require operator credentials or a custom endpoint URL and fail closed
    /// before any network I/O.
    pub fn poll(
        &self,
        key: &str,
        agent: &ureq::Agent,
        ctx: &FetchContext,
    ) -> Result<AcquiredData, SourceError> {
        let source = self
            .get(key)
            .ok_or_else(|| SourceError::new(format!("unregistered data source '{key}'")))?;
        let commercial = ctx.commercial_only || ctx.config.profile.is_commercial();
        let has_override = match key {
            "air_quality" => ctx
                .config
                .endpoints
                .air_quality
                .as_deref()
                .is_some_and(crate::config::valid_custom_endpoint),
            "flights" => {
                ctx.opensky_credentials.is_some()
                    || ctx
                        .config
                        .endpoints
                        .flights
                        .as_deref()
                        .is_some_and(crate::config::valid_custom_endpoint)
            }
            "stocks" => ctx
                .finnhub_token
                .as_deref()
                .is_some_and(|t| !t.trim().is_empty()),
            _ => false,
        };
        if commercial
            && !has_override
            && let Some(meta) = source.meta()
            && !meta.is_commercial_ready()
        {
            let prov = meta.provider_for(true);
            return Err(SourceError::new(format!(
                "source '{key}' blocked in commercial_only mode ({}): {}",
                prov.commercial_tier, prov.commercial_note
            )));
        }
        source.fetch_with(agent, ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use worlddata_catalog::{CHANNELS, SourceKind};

    #[test]
    fn builtin_registry_covers_every_live_and_hybrid_provider_and_matches_catalog() {
        let reg = SourceRegistry::builtin();
        assert_eq!(reg.keys().len(), 50);
        for key in reg.keys() {
            let src = reg.get(key).expect("registered source");
            assert!(src.meta().is_some(), "missing catalog entry for {key}");
        }
        // Every Feed/Hybrid catalog channel except composite `globe` and local ephemeris `moon`
        // must be wired in the standalone SourceRegistry.
        for ch in CHANNELS {
            if matches!(ch.source, SourceKind::Feed | SourceKind::Hybrid)
                && !matches!(ch.key, "globe" | "moon")
            {
                assert!(
                    reg.get(ch.key).is_some(),
                    "catalog feed/hybrid channel '{}' is missing from SourceRegistry",
                    ch.key
                );
            }
        }
    }

    #[test]
    fn commercial_only_mode_blocks_restricted_feeds_before_network_io() {
        let reg = SourceRegistry::builtin();
        let comm = reg.commercial_keys();
        assert_eq!(comm.len(), 47);
        assert!(comm.contains(&"yield_curve"));
        assert!(comm.contains(&"solar"));
        assert!(comm.contains(&"seismology"));
        assert!(comm.contains(&"weather"));
        assert!(comm.contains(&"weather_radar"));
        let agent = crate::providers::http::shared_agent();
        let ctx = FetchContext {
            commercial_only: true,
            ..FetchContext::default()
        };
        for restricted in ["flights", "stocks", "air_quality"] {
            assert!(!comm.contains(&restricted));
            let err = reg
                .poll(restricted, agent, &ctx)
                .expect_err("restricted feed must fail closed in commercial_only mode");
            assert!(
                err.message.contains("commercial_only"),
                "unexpected error for {restricted}: {}",
                err.message
            );
        }
    }
}
