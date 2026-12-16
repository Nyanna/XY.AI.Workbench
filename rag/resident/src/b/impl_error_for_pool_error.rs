use crate::a::pool_error::PoolError;
use crate::a::pool_error::PoolError::ShutDown;
use crate::a::pool_error::PoolError::Spawn;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for PoolError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Spawn(e) => Some(e),
            ShutDown => None,
        }
    }
}
