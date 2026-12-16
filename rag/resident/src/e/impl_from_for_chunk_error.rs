use crate::d::chunk_error::ChunkError::TopK;
use crate::d::chunk_error::ChunkError;
use crate::c::top_k_error::TopKError;
use std::convert::From;

impl<E> From<TopKError> for ChunkError<E> {
    fn from(e: TopKError) -> Self {
        TopK(e)
    }
}
