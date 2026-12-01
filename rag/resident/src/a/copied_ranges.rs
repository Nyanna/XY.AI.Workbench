use std::vec::Vec;
use tokio_util::bytes::Bytes;

pub(crate) struct CopiedRanges {
    pub(crate) file_len: u64,
    pub(crate) parts: Vec<(u64, Bytes)>,
}
