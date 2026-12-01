use crate::d::chunk_error::ChunkError;
use crate::c::top_k_error::TopKError;
use std::fmt;

impl<E: fmt::Display> fmt::Display for ChunkError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChunkError::Score(e) => write!(f, "tile scoring failed: {e}"),
            ChunkError::TopK(e) => write!(f, "top-k accumulation failed: {e}"),
        }
    }
}
