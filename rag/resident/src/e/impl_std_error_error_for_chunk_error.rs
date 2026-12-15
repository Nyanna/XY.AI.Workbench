use crate::d::chunk_error::ChunkError;
use crate::c::top_k_error::TopKError;
use std::option::Option::Some;
use std::option::Option;
use crate::d::chunk_error::ChunkError::Score;
use crate::d::chunk_error::ChunkError::TopK;
use std::error::Error;

impl<E: Error + 'static> Error for ChunkError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Score(e) => Some(e),
            TopK(e) => Some(e),
        }
    }
}
