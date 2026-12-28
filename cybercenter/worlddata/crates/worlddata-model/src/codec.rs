//! Shared zlib inflation and geographic ring projection helpers.
use flate2::read::ZlibDecoder;
use std::io::Read;

pub fn try_inflate_zlib(data: &[u8]) -> Result<Vec<u8>, std::io::Error> {
    let mut decoded = Vec::new();
    ZlibDecoder::new(data).read_to_end(&mut decoded)?;
    Ok(decoded)
}

pub fn inflate_zlib(data: &[u8]) -> Vec<u8> {
    try_inflate_zlib(data).expect("valid embedded zlib asset")
}

pub fn inflate_zlib_str(data: &[u8]) -> String {
    String::from_utf8(inflate_zlib(data)).expect("valid embedded UTF-8 asset")
}

/// Project signed longitude/latitude rings encoded in ten-thousandths of a degree.
pub fn land_rings<T>(data: &[u8], project: impl Fn(f32, f32) -> T) -> Vec<Vec<T>> {
    inflate_zlib_str(data)
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(|line| {
            line.split_whitespace()
                .map(|coord| {
                    let (x, y) = coord.split_once(',').expect("coastline coordinate");
                    project(
                        x.parse::<f32>().expect("coastline longitude") / 10000.0,
                        y.parse::<f32>().expect("coastline latitude") / 10000.0,
                    )
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    #[test]
    fn zlib_roundtrip() {
        let payload = b"WORLDDATA_ZLIB_ROUNDTRIP_0123456789\n";
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
        enc.write_all(payload).unwrap();
        let compressed = enc.finish().unwrap();
        assert_eq!(inflate_zlib(&compressed), payload);
    }
}
