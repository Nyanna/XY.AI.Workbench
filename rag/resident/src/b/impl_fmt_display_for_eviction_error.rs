use crate::a::eviction_error::EvictionError;
use std::fmt;
use crate::a::eviction_error::EvictionError::Exhausted;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EvictionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Exhausted { .. } => f.write_str("Arena erschöpft"),
        }
    }
}
