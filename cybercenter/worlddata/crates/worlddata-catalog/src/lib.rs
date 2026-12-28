//! Machine-readable, zero-UI data-source catalog, multi-axis ordering,
//! capability facets, provider license attribution, and ranked search.

pub mod order;
pub mod search;

pub use order::{Facet, SortMode, ordered_channels};
pub use search::search_channels;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Feed,
    Hybrid,
    Local,
    Archive,
    Visual,
    Reference,
}

impl SourceKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Feed => "LIVE",
            Self::Hybrid => "HYBRID",
            Self::Local => "LOCAL",
            Self::Archive => "ARCHIVE",
            Self::Visual => "VISUAL",
            Self::Reference => "REF",
        }
    }

    pub const fn short_badge(self) -> &'static str {
        match self {
            Self::Feed => "LIVE",
            Self::Hybrid => "LIVE+",
            Self::Local => "LOCAL",
            Self::Archive => "ARCH",
            Self::Visual => "VIS",
            Self::Reference => "REF",
        }
    }

    pub const fn order_weight(self) -> u8 {
        match self {
            Self::Feed => 0,
            Self::Hybrid => 1,
            Self::Local => 2,
            Self::Archive => 3,
            Self::Visual => 4,
            Self::Reference => 5,
        }
    }

    pub const fn is_live(self) -> bool {
        matches!(self, Self::Feed | Self::Hybrid)
    }

    pub const fn is_archive(self) -> bool {
        matches!(self, Self::Archive | Self::Hybrid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Flagship = 0,
    Standard = 1,
    ArchiveDeep = 2,
    Utility = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cadence {
    Realtime,
    Hourly,
    Daily,
    Periodic,
    StaticArchive,
    LocalLive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DomainMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub order: u16,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopicMeta {
    pub id: &'static str,
    pub rust_ident: &'static str,
    pub label: &'static str,
    pub domain: &'static str,
    pub domain_index: usize,
    pub order: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionMeta {
    pub id: &'static str,
    pub rust_ident: &'static str,
    pub label: &'static str,
    pub parents: &'static [&'static str],
    pub lead: &'static str,
    pub order: u16,
    pub aliases: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub license: &'static str,
    pub attribution: &'static str,
    pub commercial_ok: bool,
    pub commercial_tier: &'static str,
    pub commercial_note: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelMeta {
    pub key: &'static str,
    pub rust_ident: &'static str,
    pub title: &'static str,
    pub short: &'static str,
    pub domain: &'static str,
    pub domain_index: usize,
    pub collections: &'static [&'static str],
    pub source: SourceKind,
    pub tier: Tier,
    pub rank: u16,
    pub cadence: Cadence,
    pub mapped: bool,
    pub requires_key: bool,
    pub provider: &'static str,
    pub provider_index: usize,
    pub commercial_provider: Option<&'static str>,
    pub commercial_provider_index: Option<usize>,
    pub aliases: &'static str,
    pub description: &'static str,
    pub measurement_note: &'static str,
    pub reference_period: &'static str,
    pub source_edition: &'static str,
    pub atlas_ids: &'static [&'static str],
    pub readiness_commercial_ok: bool,
}

impl ChannelMeta {
    pub fn domain_meta(&self) -> &'static DomainMeta {
        &DOMAINS[self.domain_index]
    }

    pub fn provider_meta(&self) -> &'static ProviderMeta {
        &PROVIDERS[self.provider_index]
    }

    pub fn commercial_provider_meta(&self) -> Option<&'static ProviderMeta> {
        self.commercial_provider_index.map(|i| &PROVIDERS[i])
    }

    /// Returns the active provider metadata for either Community (`false`) or
    /// Commercial (`true`) distribution profiles.
    pub fn provider_for(&self, commercial: bool) -> &'static ProviderMeta {
        if commercial {
            self.commercial_provider_meta()
                .unwrap_or_else(|| self.provider_meta())
        } else {
            self.provider_meta()
        }
    }

    /// True when the active commercial provider and all implemented atlas readiness
    /// families targeting this channel permit commercial use.
    pub fn is_commercial_ok(&self) -> bool {
        self.provider_for(true).commercial_ok && self.readiness_commercial_ok
    }

    /// True when the channel has a keyless/open commercial-ready provider out of the box.
    pub fn is_commercial_ready(&self) -> bool {
        self.is_commercial_ok()
    }
}

include!(concat!(env!("OUT_DIR"), "/registry.rs"));

static CHANNEL_INDEX: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
    CHANNELS
        .iter()
        .enumerate()
        .map(|(i, c)| (c.key, i))
        .collect()
});

static TOPIC_IDENT_INDEX: LazyLock<HashMap<&'static str, usize>> = LazyLock::new(|| {
    TOPICS
        .iter()
        .enumerate()
        .map(|(i, t)| (t.rust_ident, i))
        .collect()
});

pub fn channel_by_key(key: &str) -> Option<&'static ChannelMeta> {
    CHANNEL_INDEX.get(key).map(|&i| &CHANNELS[i])
}

pub fn provider_for_channel(key: &str) -> Option<&'static ProviderMeta> {
    channel_by_key(key).map(ChannelMeta::provider_meta)
}

pub fn topic_by_ident(ident: &str) -> Option<&'static TopicMeta> {
    TOPIC_IDENT_INDEX.get(ident).map(|&i| &TOPICS[i])
}

pub fn domain_by_id(id: &str) -> Option<&'static DomainMeta> {
    DOMAINS.iter().find(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_contains_all_domains_topics_and_channels() {
        assert_eq!(DOMAINS.len(), 7);
        assert_eq!(TOPICS.len(), 15);
        assert_eq!(COLLECTIONS.len(), 70);
        assert_eq!(CHANNELS.len(), 224);
        assert_eq!(PROVIDERS.len(), 43);

        let radar = channel_by_key("weather_radar").expect("weather_radar");
        assert_eq!(radar.tier, Tier::Flagship);
        assert_eq!(radar.source, SourceKind::Feed);
        assert!(!radar.provider_meta().commercial_ok);
        assert_eq!(radar.provider_meta().commercial_tier, "commercial_api_plan");
        assert!(radar.is_commercial_ready());
        assert_eq!(radar.provider_for(true).id, "noaa_nexrad_iem");

        let weather = channel_by_key("weather").expect("weather");
        assert!(!weather.provider_meta().commercial_ok);
        assert!(weather.is_commercial_ready());
        assert_eq!(weather.provider_for(true).id, "met_norway");

        let stocks = channel_by_key("stocks").expect("stocks");
        assert!(!stocks.is_commercial_ready());

        let yc = channel_by_key("yield_curve").expect("yield_curve");
        assert!(yc.provider_meta().commercial_ok);
        assert_eq!(yc.provider_meta().commercial_tier, "open");
    }

    #[test]
    fn wave4_planetary_pulse_channels_and_measurement_guardrails() {
        let wave4 = [
            (
                "temp_benchmarks",
                "TempBenchmarks",
                "hadobs_metoffice",
                false,
            ),
            ("ghg_forcing", "GhgForcing", "noaa_gml", false),
            ("sea_ice_index", "SeaIceIndex", "nsidc", true),
            ("ocean_chemistry", "OceanChemistry", "hot_aloha_bats", true),
            ("renewable_shares", "RenewableShares", "eurostat", false),
            ("municipal_waste", "MunicipalWaste", "eurostat", false),
            ("rd_intensity", "RdIntensity", "eurostat", false),
            (
                "business_dynamics",
                "BusinessDynamics",
                "us_census_bea_bts",
                false,
            ),
            ("health_spending", "HealthSpending", "world_bank_wdi", true),
            ("age_dependency", "AgeDependency", "world_bank_wdi", true),
        ];

        for (key, ident, provider, mapped) in wave4 {
            let ch = channel_by_key(key).expect(key);
            assert_eq!(ch.rust_ident, ident);
            assert_eq!(ch.provider, provider);
            assert_eq!(ch.mapped, mapped);
            assert_eq!(ch.source, SourceKind::Archive);
            assert_eq!(ch.cadence, Cadence::StaticArchive);
            assert!(!ch.requires_key);
            assert!(ch.is_commercial_ready());
            assert!(
                !ch.measurement_note.is_empty(),
                "{key} missing measurement_note"
            );
            assert!(
                !ch.reference_period.is_empty(),
                "{key} missing reference_period"
            );
            assert!(
                !ch.source_edition.is_empty(),
                "{key} missing source_edition"
            );
            assert!(!ch.atlas_ids.is_empty(), "{key} missing atlas_ids");
        }

        let expected_collections: [(&str, &[&str]); 12] = [
            ("temp_benchmarks", &["planetary_pulse"]),
            ("ghg_forcing", &["planetary_pulse"]),
            ("sea_ice_index", &["planetary_pulse", "heat_budget"]),
            ("ocean_chemistry", &["planetary_pulse", "heat_budget"]),
            ("renewable_shares", &["clean_transition", "generation"]),
            ("municipal_waste", &["clean_transition"]),
            ("green_economy", &["materials", "clean_transition"]),
            (
                "material_cycles",
                &["materials", "homes", "clean_transition"],
            ),
            ("rd_intensity", &["human_pulse", "learning"]),
            ("business_dynamics", &["human_pulse"]),
            ("health_spending", &["human_pulse", "food"]),
            ("age_dependency", &["human_pulse", "cities"]),
        ];
        for (key, expected) in expected_collections {
            let ch = channel_by_key(key).expect(key);
            assert_eq!(ch.collections, expected, "{key} collections");
        }

        let temp = channel_by_key("temp_benchmarks").expect("temp_benchmarks");
        assert!(temp.measurement_note.contains("1961-1990"));
        assert!(temp.atlas_ids.contains(&"hadobs:hadcrut5"));

        let climate = channel_by_key("country_climate").expect("country_climate");
        assert_eq!(climate.provider_meta().license, "ODbL 1.0 / DbCL 1.0");
        assert!(climate.source_edition.contains("CRU-CY v4.10"));

        let crops = channel_by_key("crop_harvest").expect("crop_harvest");
        assert_eq!(crops.provider, "faostat");
        assert!(crops.is_commercial_ready());

        let fish = channel_by_key("fisheries").expect("fisheries");
        assert!(fish.measurement_note.contains("including aquatic plants"));

        let water = channel_by_key("water_use").expect("water_use");
        assert!(!water.atlas_ids.contains(&"wdi:ER.H2O.FWTL.K3"));

        let ice = channel_by_key("ice_core").expect("ice_core");
        assert_eq!(ice.provider, "noaa_ncei");

        let carbon = channel_by_key("carbon_helix").expect("carbon_helix");
        assert_eq!(carbon.source_edition, "NOAA GML 2026-07-17");

        let sections = channel_by_key("ocean_sections").expect("ocean_sections");
        assert_eq!(sections.source_edition, "GO-SHIP Easy Ocean 2025");

        let mag = channel_by_key("pacific_magnetics").expect("pacific_magnetics");
        assert!(mag.provider_meta().attribution.contains("GFZ Potsdam"));

        let tortugas = channel_by_key("tortugas_cutaway").expect("tortugas_cutaway");
        assert_eq!(tortugas.provider, "noaa_ngs");
        let ngs = tortugas.provider_meta();
        assert_eq!(ngs.name, "NOAA National Geodetic Survey / Digital Coast");
        assert!(tortugas.is_commercial_ready());

        let gamma = channel_by_key("gamma_lab").expect("gamma_lab");
        assert_eq!(gamma.provider, "national_open_portals");
        assert!(gamma.is_commercial_ready());
        let gatun = channel_by_key("gatun_replay").expect("gatun_replay");
        assert_eq!(gatun.provider, "national_open_portals");
        assert!(gatun.is_commercial_ready());
        let portals = gamma.provider_meta();
        assert!(portals.license.contains("Datenlizenz Deutschland 2.0"));
        assert!(portals.license.contains("DATA.GOV.HK Terms"));
        assert!(portals.license.contains("Licence Ouverte 2.0"));

        let annotated = CHANNELS
            .iter()
            .filter(|c| !c.measurement_note.is_empty())
            .count();
        assert!(annotated >= 35);
    }

    #[test]
    fn wave5_currents_channels_and_measurement_guardrails() {
        let wave5 = [
            ("energy_prices", "EnergyPrices", "eurostat", false),
            ("air_transport", "AirTransport", "eurostat", false),
            ("gender_parity", "GenderParity", "world_bank_wdi", true),
            ("methane_nitrous", "MethaneNitrous", "noaa_gml", false),
        ];

        for (key, ident, provider, mapped) in wave5 {
            let ch = channel_by_key(key).expect(key);
            assert_eq!(ch.rust_ident, ident);
            assert_eq!(ch.provider, provider);
            assert_eq!(ch.mapped, mapped);
            assert_eq!(ch.source, SourceKind::Archive);
            assert_eq!(ch.tier, Tier::ArchiveDeep);
            assert_eq!(ch.cadence, Cadence::StaticArchive);
            assert!(!ch.requires_key);
            assert!(ch.is_commercial_ready());
            assert!(
                !ch.measurement_note.is_empty(),
                "{key} missing measurement_note"
            );
            assert!(
                !ch.reference_period.is_empty(),
                "{key} missing reference_period"
            );
            assert!(
                !ch.source_edition.is_empty(),
                "{key} missing source_edition"
            );
            assert!(!ch.atlas_ids.is_empty(), "{key} missing atlas_ids");

            let (expected_collections, expected_atlas_ids): (&[&str], &[&str]) = match key {
                "energy_prices" => (
                    &["clean_transition"],
                    &[
                        "eurostat:nrg_pc_204",
                        "eurostat:nrg_pc_202",
                        "eurostat:nrg_pc_205",
                    ],
                ),
                "air_transport" => (&["aviation"], &["eurostat:avia_paoc"]),
                "gender_parity" => (
                    &["human_pulse"],
                    &[
                        "wdi:SL.TLF.CACT.FE.ZS",
                        "wdi:SL.TLF.CACT.MA.ZS",
                        "wdi:SL.TLF.CACT.FM.ZS",
                        "wdi:SE.ENR.PRSC.FM.ZS",
                        "wdi:SG.GEN.PARL.ZS",
                    ],
                ),
                "methane_nitrous" => (
                    &["planetary_pulse"],
                    &["noaa_gml:ch4_mm_gl", "noaa_gml:n2o_mm_gl"],
                ),
                other => panic!("unexpected wave5 channel {other}"),
            };
            assert_eq!(ch.collections, expected_collections, "{key} collections");
            assert_eq!(ch.atlas_ids, expected_atlas_ids, "{key} atlas_ids");
        }
    }

    #[test]
    fn commercial_ok_respects_readiness_restrictions() {
        let mut total_comm = 0;
        for ch in CHANNELS {
            assert_eq!(ch.is_commercial_ok(), ch.is_commercial_ready());
            if ch.is_commercial_ok() {
                total_comm += 1;
            }
        }
        assert_eq!(total_comm, 220);

        let ghg = *channel_by_key("ghg_forcing").expect("ghg_forcing");
        assert!(ghg.readiness_commercial_ok);
        assert!(ghg.is_commercial_ok());

        let mut restricted = ghg;
        restricted.readiness_commercial_ok = false;
        assert!(!restricted.is_commercial_ok());
        assert!(!restricted.is_commercial_ready());

        let aq = channel_by_key("air_quality").expect("air_quality");
        assert!(!aq.is_commercial_ok());
        assert!(aq.measurement_note.contains("PM2.5"));
        assert!(aq.measurement_note.contains("PM10"));
        assert!(aq.measurement_note.contains("US AQI"));
        assert!(!aq.measurement_note.contains("O3"));
        assert!(!aq.measurement_note.contains("NO2"));
    }
}
