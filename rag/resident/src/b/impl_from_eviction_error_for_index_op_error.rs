use crate::a::eviction_error::EvictionError;
use crate::a::index_op_error::IndexOpError;
use std::convert::From;

impl From<EvictionError> for IndexOpError {
    fn from(e: EvictionError) -> Self {
        match e {
            EvictionError::Exhausted { requested, available } => {
                IndexOpError::ArenaExhausted {
                    requested,
                    available,
                }
            }
        }
    }
}
