use crate::a::pool_error::PoolError;
use std::fmt;

impl fmt::Display for PoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PoolError::Spawn(e) => write!(f, "failed to spawn worker thread: {e}"),
            PoolError::ShutDown => write!(f, "pool has been shut down"),
        }
    }
}
