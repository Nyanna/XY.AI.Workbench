use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) trait FormatDecoder: Send + Sync {
    fn read_info(&self, bytes: &[u8]) -> Result<FileInfo, String>;
    fn read_ids_stamps(
        &self,
        bytes: &[u8],
        info: &FileInfo,
    ) -> Result<Vec<(u64, u64)>, String>;
    fn decode_rows(
        &self,
        bytes: &[u8],
        info: &FileInfo,
        start: u64,
        end: u64,
    ) -> Result<DecodedBatch, String>;
    fn verify(&self, bytes: &[u8], info: &FileInfo) -> Result<(), String>;
}
