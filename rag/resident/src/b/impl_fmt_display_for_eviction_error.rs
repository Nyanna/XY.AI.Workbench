use crate::a::eviction_error::EvictionError;
use std::fmt;

impl fmt::Display for EvictionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvictionError::Exhausted { .. } => f.write_str("Arena erschöpft"),
        }
    }
}
