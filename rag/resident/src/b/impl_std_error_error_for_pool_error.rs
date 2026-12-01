use crate::a::pool_error::PoolError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for PoolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PoolError::Spawn(e) => Some(e),
            PoolError::ShutDown => None,
        }
    }
}
