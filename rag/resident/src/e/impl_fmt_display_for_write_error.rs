use crate::b::event_error::EventError;
use crate::a::max_tokens_segment::MAX_TOKENSSegment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use std::fmt;

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::TokensOutOfRange { tokens } => {
                write!(f, "token count {tokens} exceeds {MAX_TOKENSSegment}")
            }
            WriteError::TokensExceedClass { tokens, max } => {
                write!(f, "token count {tokens} exceeds class limit {max}")
            }
            WriteError::NoFreeSlot => f.write_str("no free slot left in the segment"),
            WriteError::NotReady => f.write_str("transfer event is not complete"),
            WriteError::ForeignReservation => {
                f.write_str("reservation belongs to another writer")
            }
            WriteError::NotReserved { slot } => {
                write!(f, "slot {} is not in the reserved state", slot.0)
            }
            WriteError::InvalidCentroid => {
                f.write_str("centroid id u32::MAX is reserved")
            }
            WriteError::Busy => f.write_str("open reservations or queued commits"),
            WriteError::RebuildTarget => f.write_str("rebuild target does not fit"),
            WriteError::Event(e) => write!(f, "event error: {e}"),
            WriteError::Slot(e) => write!(f, "slot error: {e}"),
        }
    }
}
