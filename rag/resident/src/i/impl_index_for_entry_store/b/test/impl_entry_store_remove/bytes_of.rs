use crate::a::shared_bytes::SharedBytes;
use std::vec::Vec;

pub(crate) fn bytes_of(shared: &SharedBytes) -> Vec<u8> {
    shared.to_vec()
}
