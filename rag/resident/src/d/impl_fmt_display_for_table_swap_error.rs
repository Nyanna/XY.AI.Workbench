use crate::b::allocator_error::AllocatorError;
use crate::a::reader_id::ReaderId;
use crate::c::table_swap_error::TableSwapError;
use std::fmt;
use crate::c::table_swap_error::TableSwapError::Allocation;
use crate::c::table_swap_error::TableSwapError::Decode;
use crate::c::table_swap_error::TableSwapError::EpochAhead;
use crate::c::table_swap_error::TableSwapError::NoTable;
use crate::c::table_swap_error::TableSwapError::StaleMapping;
use crate::c::table_swap_error::TableSwapError::UnknownReader;
use crate::c::table_swap_error::TableSwapError::Write;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for TableSwapError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            StaleMapping { .. } => write!(f, "stale Mapping"),
            Allocation(e) => write!(f, "table allocation failed: {e}"),
            Write(text) => write!(f, "table write failed: {text}"),
            NoTable => write!(f, "no table published"),
            UnknownReader(id) => write!(f, "unknown reader {}", id.0),
            EpochAhead { reported, published } => {
                write!(
                    f,
                    "reported epoch {reported} is ahead of published epoch {published}"
                )
            }
            Decode(text) => write!(f, "table decode failed: {text}"),
        }
    }
}
