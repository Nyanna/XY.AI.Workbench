use crate::a::pool_error::PoolError;
use std::fmt;
use crate::a::pool_error::PoolError::ShutDown;
use crate::a::pool_error::PoolError::Spawn;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for PoolError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Spawn(e) => write!(f, "failed to spawn worker thread: {e}"),
            ShutDown => write!(f, "pool has been shut down"),
        }
    }
}
