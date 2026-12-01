use crate::a::index_op_error::IndexOpError;
use std::fmt;

impl fmt::Display for IndexOpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexOpError::ArenaExhausted { .. } => f.write_str("Arena erschöpft"),
            IndexOpError::Transfer(text) => f.write_str(text),
        }
    }
}
