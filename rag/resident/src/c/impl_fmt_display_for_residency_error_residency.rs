use crate::b::residency_error_residency::ResidencyErrorResidency::AlreadyRegistered;
use crate::b::residency_error_residency::ResidencyErrorResidency::Backend;
use crate::b::residency_error_residency::ResidencyErrorResidency::InvalidSpec;
use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::index_id::IndexId;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use std::fmt;

impl Display for ResidencyErrorResidency {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnknownIndex(id) => {
                write!(f, "unknown index: {}", id.as_str())
            }
            AlreadyRegistered(id) => {
                write!(f, "index already registered: {}", id.as_str())
            }
            InvalidSpec => write!(f, "invalid index spec"),
            Backend(msg) => write!(f, "backend error: {msg}"),
        }
    }
}
