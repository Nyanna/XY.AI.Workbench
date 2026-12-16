#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use std::clone::Clone;
use std::vec::Vec;

pub(crate) fn bytes(b: &MemBackendEmbedding) -> Vec<u8> {
    b.data.lock().unwrap().clone()
}
