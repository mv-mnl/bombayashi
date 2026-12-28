//! Deterministic multi-axis ordering and capability facet filters shared by all UIs.
use crate::{CHANNELS, ChannelMeta, DOMAINS, DomainMeta, SourceKind, Tier};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortMode {
    /// Flagship operations first, then capability weight, domain order, editorial rank, title.
    #[default]
    Logical,
    /// Grouped strictly by Domain order, then tier, rank, title.
    ByDomain,
    /// Classic A-Z title order.
    Alphabetical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Facet {
    #[default]
    All,
    Live,
    Local,
    Archive,
    Mapped,
    Visual,
}

impl Facet {
    pub const ALL: [Self; 6] = [
        Self::All,
        Self::Live,
        Self::Local,
        Self::Archive,
        Self::Mapped,
        Self::Visual,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Live => "Live",
            Self::Local => "Local",
            Self::Archive => "Archive",
            Self::Mapped => "Mapped",
            Self::Visual => "Visual",
        }
    }

    pub const fn matches(self, ch: &ChannelMeta) -> bool {
        match self {
            Self::All => true,
            Self::Live => ch.source.is_live(),
            Self::Local => matches!(ch.source, SourceKind::Local),
            Self::Archive => ch.source.is_archive(),
            Self::Mapped => ch.mapped,
            Self::Visual => matches!(ch.source, SourceKind::Visual | SourceKind::Reference),
        }
    }
}

pub fn logical_sort_key(ch: &ChannelMeta) -> (u8, u8, u16, u16, &'static str) {
    (
        ch.tier as u8,
        ch.source.order_weight(),
        ch.domain_meta().order,
        ch.rank,
        ch.title,
    )
}

pub fn domain_sort_key(ch: &ChannelMeta) -> (u16, u8, u8, u16, &'static str) {
    (
        ch.domain_meta().order,
        ch.tier as u8,
        ch.source.order_weight(),
        ch.rank,
        ch.title,
    )
}

static LOGICAL_ORDER: LazyLock<Vec<&'static ChannelMeta>> = LazyLock::new(|| {
    let mut items: Vec<_> = CHANNELS.iter().collect();
    items.sort_by_key(|c| logical_sort_key(c));
    items
});

static BY_DOMAIN_ORDER: LazyLock<Vec<&'static ChannelMeta>> = LazyLock::new(|| {
    let mut items: Vec<_> = CHANNELS.iter().collect();
    items.sort_by_key(|c| domain_sort_key(c));
    items
});

static ALPHA_ORDER: LazyLock<Vec<&'static ChannelMeta>> = LazyLock::new(|| {
    let mut items: Vec<_> = CHANNELS.iter().collect();
    items.sort_by_key(|c| c.title);
    items
});

pub fn ordered_channels(
    mode: SortMode,
    facet: Facet,
    commercial_only: bool,
) -> Vec<&'static ChannelMeta> {
    let base: &[&'static ChannelMeta] = match mode {
        SortMode::Logical => &LOGICAL_ORDER,
        SortMode::ByDomain => &BY_DOMAIN_ORDER,
        SortMode::Alphabetical => &ALPHA_ORDER,
    };
    base.iter()
        .copied()
        .filter(|ch| facet.matches(ch) && (!commercial_only || ch.is_commercial_ready()))
        .collect()
}

pub fn domain_sections(
    facet: Facet,
    commercial_only: bool,
) -> Vec<(&'static DomainMeta, Vec<&'static ChannelMeta>)> {
    let ordered = ordered_channels(SortMode::ByDomain, facet, commercial_only);
    let mut out = Vec::new();
    for dom in DOMAINS {
        let items: Vec<_> = ordered
            .iter()
            .copied()
            .filter(|ch| ch.domain == dom.id)
            .collect();
        if !items.is_empty() {
            out.push((dom, items));
        }
    }
    out
}

pub fn flagship_channels(commercial_only: bool) -> Vec<&'static ChannelMeta> {
    LOGICAL_ORDER
        .iter()
        .copied()
        .filter(|ch| ch.tier == Tier::Flagship && (!commercial_only || ch.is_commercial_ready()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_order_leads_with_flagship_operations_not_aerosol_prism() {
        let list = ordered_channels(SortMode::Logical, Facet::All, false);
        assert_eq!(list[0].key, "globe");
        assert_eq!(list[1].key, "weather_radar");
        assert_eq!(list[2].key, "flights");
        assert!(list.iter().position(|c| c.key == "aerosol_prism").unwrap() > 15);
    }

    #[test]
    fn live_facet_excludes_pure_archives_and_visuals() {
        let live = ordered_channels(SortMode::Logical, Facet::Live, false);
        assert!(!live.is_empty());
        assert!(live.iter().all(|c| c.source.is_live()));
        let arch = ordered_channels(SortMode::Logical, Facet::Archive, false);
        assert!(arch.iter().all(|c| c.source.is_archive()));
        let sections = domain_sections(Facet::All, true);
        assert_eq!(sections.first().unwrap().0.id, "operations");
        // Verify ByDomain produces contiguous unique domains (no duplicate headers)
        let by_dom = ordered_channels(SortMode::ByDomain, Facet::All, false);
        let mut seen = Vec::new();
        for ch in by_dom {
            if seen.last().copied() != Some(ch.domain) {
                assert!(
                    !seen.contains(&ch.domain),
                    "duplicate domain block: {}",
                    ch.domain
                );
                seen.push(ch.domain);
            }
        }
        assert_eq!(seen.len(), DOMAINS.len());
        // Commercial-only filter keeps commercial-ready channels (including MET Norway weather
        // and NOAA/IEM NEXRAD radar) while excluding paid/key-gated feeds without open defaults.
        let comm = ordered_channels(SortMode::Logical, Facet::All, true);
        assert!(
            !comm
                .iter()
                .any(|c| c.key == "stocks" || c.key == "air_quality")
        );
        assert!(
            comm.iter()
                .any(|c| c.key == "weather" && c.is_commercial_ready())
        );
        assert!(
            comm.iter()
                .any(|c| c.key == "weather_radar" && c.is_commercial_ready())
        );
        assert!(
            comm.iter()
                .any(|c| c.key == "yield_curve" && c.provider == "us_treasury")
        );
    }
}
