use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::shared_bytes::SharedBytes;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl FormatDecoder for MockIndexOpen {
    fn decode_rows(
        &self,
        _: &[u8],
        _: &FileInfo,
        start: u64,
        end: u64,
    ) -> Result<DecodedBatch, String> {
        self.decodes.fetch_add(1, SeqCst);
        if self.fail_batch_start == Some(start) {
            return Err("bad batch".into());
        }
        let rows = start..end;
        Ok(DecodedBatch {
            vectors: rows.clone().map(|r| vec![r as u8; 2].into()).collect(),
            metas: rows.map(|r| vec![r as u8].into()).collect(),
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
        match &self.verify_err {
            Some(e) => Err(e.clone()),
            None => Ok(()),
        }
    }
}
