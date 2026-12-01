use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::a::slot_kernel::SlotKernel;
use std::fmt;

impl fmt::Display for HitResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HitResolveError::SlotOutOfRange => write!(f, "slot out of range"),
            HitResolveError::StaleGeneration => write!(f, "stale generation"),
            HitResolveError::MissingMapping { generation, slot } => {
                write!(
                    f, "missing mapping (generation {}, slot {})", generation.0, slot.0
                )
            }
        }
    }
}
