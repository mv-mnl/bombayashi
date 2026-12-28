//! Shared geographic centroid lookup backed by `worlddata-assets`.
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub fn country_position(country: &str) -> Option<(f64, f64)> {
    static POSITIONS: OnceLock<BTreeMap<&'static str, (f64, f64)>> = OnceLock::new();
    POSITIONS
        .get_or_init(|| {
            worlddata_assets::map::COUNTRIES_TXT
                .lines()
                .filter_map(|line| {
                    let mut fields = line.split_ascii_whitespace();
                    Some((
                        fields.next()?,
                        (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?),
                    ))
                })
                .collect()
        })
        .get(country)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn country_centroids_resolve_known_iso_codes() {
        let us = country_position("US").expect("US centroid");
        assert!(us.0.is_finite() && us.1.is_finite());
        assert!(country_position("DE").is_some());
    }
}
