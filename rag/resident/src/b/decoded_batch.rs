use crate::a::shared_bytes::SharedBytes;
use std::vec::Vec;

/// Decoded rows of one batch; row index is relative to the batch start.
pub(crate) struct DecodedBatch {
    pub(crate) vectors: Vec<SharedBytes>,
    pub(crate) metas: Vec<SharedBytes>,
}
