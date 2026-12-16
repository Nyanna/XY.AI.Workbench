use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use crate::a::index_op_error::IndexOpError::Transfer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::index_op_error::IndexOpError;
use std::fmt;

impl Display for IndexOpError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ArenaExhausted { .. } => f.write_str("Arena erschöpft"),
            Transfer(text) => f.write_str(text),
        }
    }
}
