use crate::a::residency_error_index::ResidencyErrorIndex;
use std::fmt;
use crate::a::residency_error_index::ResidencyErrorIndex::NotAttached;
use crate::a::residency_error_index::ResidencyErrorIndex::TaskAborted;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ResidencyErrorIndex {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NotAttached => f.write_str("index not attached"),
            TaskAborted => f.write_str("read task aborted"),
        }
    }
}
