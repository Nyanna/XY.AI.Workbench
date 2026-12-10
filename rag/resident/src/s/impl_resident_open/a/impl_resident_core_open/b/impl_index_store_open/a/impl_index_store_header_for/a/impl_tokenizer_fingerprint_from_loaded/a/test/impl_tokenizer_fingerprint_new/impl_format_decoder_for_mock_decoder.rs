use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_decoder::MockDecoder;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_meta_fn::file_meta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl FormatDecoder for MockDecoder {
    fn decode_rows(
        &self,
        _: &[u8],
        _: &FileInfo,
        start: u64,
        end: u64,
    ) -> Result<DecodedBatch, String> {
        if self.fail_rows {
            return Err("boom".into());
        }
        let ids: Vec<u64> = (start..end).map(|r| self.ids[r as usize].0).collect();
        Ok(DecodedBatch {
            vectors: ids
                .iter()
                .map(|&id| {
                    if self.short_vector_id == Some(id) {
                        vec![id as u8; 2].into()
                    } else {
                        vec_of(id as u8).into()
                    }
                })
                .collect(),
            metas: ids.iter().map(|&id| file_meta(id).into()).collect(),
        })
    }

    fn read_ids_stamps(
        &self,
        _: &[u8],
        _: &FileInfo,
    ) -> Result<Vec<(u64, u64)>, String> {
        Ok(self.ids.clone())
    }

    fn read_info(&self, _: &[u8]) -> Result<FileInfo, String> {
        Ok(FileInfo {
            schema_version: 1,
            model_id: "m".into(),
            model_revision: "r".into(),
            row_groups: 1,
            rows: self.ids.len() as u64,
            stored_max_stamp: self.stored_max,
        })
    }

    fn verify(&self, _: &[u8], _: &FileInfo) -> Result<(), String> {
        Ok(())
    }
}
