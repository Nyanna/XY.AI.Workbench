use crate::d::chunk_error::ChunkError;
use crate::c::top_k_error::TopKError;
use std::option::Option::Some;
use std::option::Option;

impl<E: std::error::Error + 'static> std::error::Error for ChunkError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ChunkError::Score(e) => Some(e),
            ChunkError::TopK(e) => Some(e),
        }
    }
}
