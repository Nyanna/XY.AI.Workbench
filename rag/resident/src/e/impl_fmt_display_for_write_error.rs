use crate::d::write_error::WriteError::Busy;
use crate::d::write_error::WriteError::Event;
use crate::d::write_error::WriteError::ForeignReservation;
use crate::d::write_error::WriteError::InvalidCentroid;
use crate::d::write_error::WriteError::NoFreeSlot;
use crate::d::write_error::WriteError::NotReady;
use crate::d::write_error::WriteError::NotReserved;
use crate::d::write_error::WriteError::RebuildTarget;
use crate::d::write_error::WriteError::Slot;
use crate::d::write_error::WriteError::TokensExceedClass;
use crate::d::write_error::WriteError::TokensOutOfRange;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::event_error::EventError;
use crate::a::max_tokens_segment::MAX_TOKENSSegment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use std::fmt;

impl Display for WriteError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            TokensOutOfRange { tokens } => {
                write!(f, "token count {tokens} exceeds {MAX_TOKENSSegment}")
            }
            TokensExceedClass { tokens, max } => {
                write!(f, "token count {tokens} exceeds class limit {max}")
            }
            NoFreeSlot => f.write_str("no free slot left in the segment"),
            NotReady => f.write_str("transfer event is not complete"),
            ForeignReservation => {
                f.write_str("reservation belongs to another writer")
            }
            NotReserved { slot } => {
                write!(f, "slot {} is not in the reserved state", slot.0)
            }
            InvalidCentroid => {
                f.write_str("centroid id u32::MAX is reserved")
            }
            Busy => f.write_str("open reservations or queued commits"),
            RebuildTarget => f.write_str("rebuild target does not fit"),
            Event(e) => write!(f, "event error: {e}"),
            Slot(e) => write!(f, "slot error: {e}"),
        }
    }
}
