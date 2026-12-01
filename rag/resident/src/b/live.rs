use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use std::clone::Clone;

#[derive(Clone)]
pub(crate) struct Live {
    pub(crate) vector: SharedBytes,
    pub(crate) meta: SharedBytes,
    pub(crate) stamp: Stamp,
    pub(crate) checksum: u64,
}
