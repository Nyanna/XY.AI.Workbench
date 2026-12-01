use crate::b::embedding_write::EmbeddingWrite;
use crate::a::readback_error::ReadbackError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DeferReason {
    UnmappedAddress(EmbeddingWrite),
    Readback(ReadbackError),
}
