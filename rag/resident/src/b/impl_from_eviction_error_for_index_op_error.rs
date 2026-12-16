use crate::a::eviction_error::EvictionError;
use crate::a::index_op_error::IndexOpError;
use crate::a::eviction_error::EvictionError::Exhausted;
use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use std::convert::From;

impl From<EvictionError> for IndexOpError {
    fn from(e: EvictionError) -> Self {
        match e {
            Exhausted { requested, available } => {
                ArenaExhausted {
                    requested,
                    available,
                }
            }
        }
    }
}
