//! Declarative compressed archive pack blueprint for offline scientific and
//! economic datasets (records, world indicators, spectra, sections).
use crate::SourceError;
use serde::de::DeserializeOwned;
use worlddata_model::codec::try_inflate_zlib;

#[derive(Clone, Copy, Debug)]
pub struct ArchiveEntry {
    pub offset: usize,
    pub length: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct ArchivePack {
    pub bytes: &'static [u8],
    pub entries: &'static [ArchiveEntry],
}

impl ArchivePack {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn read_raw(&self, index: usize) -> Result<Vec<u8>, SourceError> {
        let entry = self
            .entries
            .get(index)
            .ok_or_else(|| SourceError::new("Archive entry index out of range"))?;
        let end = entry
            .offset
            .checked_add(entry.length)
            .filter(|&e| e <= self.bytes.len())
            .ok_or_else(|| SourceError::new("Archive entry slice out of bounds"))?;
        try_inflate_zlib(&self.bytes[entry.offset..end])
            .map_err(|e| SourceError::new(format!("Archive zlib decode failed: {e}")))
    }

    pub fn read_json<T: DeserializeOwned>(&self, index: usize) -> Result<T, SourceError> {
        let raw = self.read_raw(index)?;
        serde_json::from_slice(&raw)
            .map_err(|e| SourceError::new(format!("Archive JSON decode failed: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    #[test]
    fn archive_pack_reads_indexed_zlib_json() {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
        enc.write_all(br#"{"value":42}"#).unwrap();
        let bytes: &'static [u8] = Box::leak(enc.finish().unwrap().into_boxed_slice());
        let entries: &'static [ArchiveEntry] = Box::leak(
            vec![ArchiveEntry {
                offset: 0,
                length: bytes.len(),
            }]
            .into_boxed_slice(),
        );
        let pack = ArchivePack { bytes, entries };
        let decoded: serde_json::Value = pack.read_json(0).unwrap();
        assert_eq!(decoded["value"], 42);

        let corrupt = ArchivePack {
            bytes: b"not-valid-zlib-data",
            entries: &[ArchiveEntry {
                offset: 0,
                length: 19,
            }],
        };
        assert!(corrupt.read_raw(0).is_err());
    }
}
