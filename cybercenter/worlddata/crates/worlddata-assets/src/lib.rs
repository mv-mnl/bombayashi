//! Embedded geographic map vectors, offline scientific/economic fixtures, and
//! build-time zlib-compressed datasets owned by WorldData (`MIT OR Apache-2.0`).

pub const ASSETS_DIR: &str = env!("WORLDDATA_ASSETS_DIR");
pub const FIXTURES_DIR: &str = env!("WORLDDATA_FIXTURES_DIR");
pub const COMPRESSED_DIR: &str = env!("WORLDDATA_COMPRESSED_DIR");

/// Shared geographic vector and boundary packs used by both CyberCenter and WorldCenter.
pub mod map {
    pub const BORDERS_ZLIB: &[u8] = include_bytes!(concat!(
        env!("WORLDDATA_COMPRESSED_DIR"),
        "/borders.txt.zlib"
    ));
    pub const COASTLINES_ZLIB: &[u8] = include_bytes!(concat!(
        env!("WORLDDATA_COMPRESSED_DIR"),
        "/coastlines.txt.zlib"
    ));
    pub const PLATES_ZLIB: &[u8] = include_bytes!(concat!(
        env!("WORLDDATA_COMPRESSED_DIR"),
        "/plates.txt.zlib"
    ));
    pub const COUNTRIES_TXT: &str =
        include_str!(concat!(env!("WORLDDATA_ASSETS_DIR"), "/countries.txt"));
    pub const LOCATOR_LAND_Z: &[u8] =
        include_bytes!(concat!(env!("WORLDDATA_ASSETS_DIR"), "/locator-land.z"));
    pub const LOCATOR_REGION_Z: &[u8] =
        include_bytes!(concat!(env!("WORLDDATA_ASSETS_DIR"), "/locator-region.z"));
}

#[cfg(test)]
mod tests {
    use super::map;

    #[test]
    fn shared_map_assets_are_non_empty() {
        assert!(!map::BORDERS_ZLIB.is_empty());
        assert!(!map::COASTLINES_ZLIB.is_empty());
        assert!(!map::PLATES_ZLIB.is_empty());
        assert!(map::COUNTRIES_TXT.contains("US"));
        assert!(!map::LOCATOR_LAND_Z.is_empty());
        assert!(!map::LOCATOR_REGION_Z.is_empty());
    }
}
