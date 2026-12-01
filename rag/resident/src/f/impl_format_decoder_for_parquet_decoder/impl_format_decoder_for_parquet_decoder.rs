use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::guarded::guarded;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl FormatDecoder for ParquetDecoder {
    fn decode_rows(
        &self,
        bytes: &[u8],
        info: &FileInfo,
        start: u64,
        end: u64,
    ) -> Result<DecodedBatch, String> {
        guarded(|| self.decode_rows_inner(bytes, info, start, end)).map_err(|e| e.to_string())
    }

    fn read_ids_stamps(&self, bytes: &[u8], info: &FileInfo) -> Result<Vec<(u64, u64)>, String> {
        guarded(|| self.read_ids_stamps_inner(bytes, info)).map_err(|e| e.to_string())
    }

    fn read_info(&self, bytes: &[u8]) -> Result<FileInfo, String> {
        guarded(|| self.read_info_inner(bytes)).map_err(|e| e.to_string())
    }

    fn verify(&self, bytes: &[u8], info: &FileInfo) -> Result<(), String> {
        guarded(|| self.verify_inner(bytes, info)).map_err(|e| e.to_string())
    }
}
