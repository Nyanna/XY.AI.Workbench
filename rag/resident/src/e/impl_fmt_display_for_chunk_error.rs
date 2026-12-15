use crate::d::chunk_error::ChunkError;
use crate::c::top_k_error::TopKError;
use std::fmt;
use crate::d::chunk_error::ChunkError::Score;
use crate::d::chunk_error::ChunkError::TopK;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl<E: Display> Display for ChunkError<E> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Score(e) => write!(f, "tile scoring failed: {e}"),
            TopK(e) => write!(f, "top-k accumulation failed: {e}"),
        }
    }
}
