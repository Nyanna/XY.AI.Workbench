use crate::b::hit_resolve_error::HitResolveError::MissingMapping;
use crate::b::hit_resolve_error::HitResolveError::SlotOutOfRange;
use crate::b::hit_resolve_error::HitResolveError::StaleGeneration;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::a::slot_kernel::SlotKernel;
use std::fmt;

impl Display for HitResolveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            SlotOutOfRange => write!(f, "slot out of range"),
            StaleGeneration => write!(f, "stale generation"),
            MissingMapping { generation, slot } => {
                write!(
                    f, "missing mapping (generation {}, slot {})", generation.0, slot.0
                )
            }
        }
    }
}
