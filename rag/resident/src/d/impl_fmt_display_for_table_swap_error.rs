use crate::b::allocator_error::AllocatorError;
use crate::a::reader_id::ReaderId;
use crate::c::table_swap_error::TableSwapError;
use std::fmt;

impl fmt::Display for TableSwapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableSwapError::StaleMapping { .. } => write!(f, "stale Mapping"),
            TableSwapError::Allocation(e) => write!(f, "table allocation failed: {e}"),
            TableSwapError::Write(text) => write!(f, "table write failed: {text}"),
            TableSwapError::NoTable => write!(f, "no table published"),
            TableSwapError::UnknownReader(id) => write!(f, "unknown reader {}", id.0),
            TableSwapError::EpochAhead { reported, published } => {
                write!(
                    f,
                    "reported epoch {reported} is ahead of published epoch {published}"
                )
            }
            TableSwapError::Decode(text) => write!(f, "table decode failed: {text}"),
        }
    }
}
