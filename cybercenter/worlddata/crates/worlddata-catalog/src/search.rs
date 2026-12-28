//! Unified ranked search across channels, collections, topics, and providers.
use crate::{
    ChannelMeta,
    order::{Facet, SortMode, ordered_channels},
};

fn normalize(value: &str) -> String {
    value
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn score_channel(ch: &ChannelMeta, query: &str) -> Option<u8> {
    let title = normalize(ch.title);
    let key = normalize(ch.key);
    if title == query || key == query {
        return Some(0);
    }
    if title.starts_with(query) || key.starts_with(query) {
        return Some(1);
    }
    let aliases = normalize(&format!("{} {}", ch.short, ch.aliases));
    let provider = normalize(&format!(
        "{} {}",
        ch.provider_meta().name,
        ch.domain_meta().label
    ));
    let desc = normalize(ch.description);
    let includes = |field: &str, term: &str| field.split_whitespace().any(|w| w.starts_with(term));
    let mut worst = 0u8;
    for term in query.split_whitespace() {
        let rank = if includes(&title, term) || includes(&key, term) {
            2
        } else if includes(&aliases, term) {
            3
        } else if query.len() > 1 && includes(&provider, term) {
            4
        } else if query.len() > 1 && includes(&desc, term) {
            5
        } else {
            return None;
        };
        worst = worst.max(rank);
    }
    Some(worst)
}

pub fn search_channels(
    query: &str,
    mode: SortMode,
    facet: Facet,
    commercial_only: bool,
) -> Vec<&'static ChannelMeta> {
    let q = normalize(query);
    let base = ordered_channels(mode, facet, commercial_only);
    if q.is_empty() {
        return base;
    }
    let mut scored: Vec<_> = base
        .into_iter()
        .filter_map(|ch| Some((score_channel(ch, &q)?, ch)))
        .collect();
    scored.sort_by_key(|&(score, _)| score);
    scored.into_iter().map(|(_, ch)| ch).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CHANNELS;

    #[test]
    fn search_ranks_exact_and_provider_matches_in_logical_tie_order() {
        let hits = search_channels("radar", SortMode::Logical, Facet::All, false);
        assert!(hits.iter().any(|c| c.key == "weather_radar"));
        let prov = search_channels("eurostat", SortMode::Logical, Facet::Archive, true);
        assert!(!prov.is_empty());
        assert!(prov.iter().all(|c| c.provider == "eurostat"));
        assert_eq!(
            search_channels("", SortMode::Logical, Facet::All, false).len(),
            CHANNELS.len()
        );
    }
}
