use crate::a::residency_error_index::ResidencyErrorIndex;
use std::fmt;

impl fmt::Display for ResidencyErrorIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResidencyErrorIndex::NotAttached => f.write_str("index not attached"),
            ResidencyErrorIndex::TaskAborted => f.write_str("read task aborted"),
        }
    }
}
