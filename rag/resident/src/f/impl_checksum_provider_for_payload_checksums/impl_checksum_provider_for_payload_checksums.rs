use crate::b::checksum_provider::ChecksumProvider;
use crate::c::decode_error::DecodeError;
use crate::a::entry_id::EntryId;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::d::compute_checksum_parts::compute_checksum_parts;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::b::extend_checksum::extend_checksum;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::path::Path;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl ChecksumProvider for PayloadChecksums {
    fn checksum(&self, _id: EntryId, vector: &[u8], meta: &[u8]) -> Result<u64, String> {
        let fields = crate::c::decode_meta::decode_meta::decode_meta(meta)
            .map_err(|e| e.to_string())?;
        Ok(
            extend_checksum(
                compute_checksum_parts(
                    vector,
                    &fields.target_file,
                    fields.char_start,
                    fields.char_end,
                ),
                &fields.extension,
            ),
        )
    }

    fn stored_checksums(&self, path: &Path) -> Result<Vec<(EntryId, u64)>, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        self.decoder
            .read_stored_checksums(&bytes)
            .map(|pairs| pairs.into_iter().map(|(id, sum)| (EntryId(id), sum)).collect())
            .map_err(|e| e.to_string())
    }
}
