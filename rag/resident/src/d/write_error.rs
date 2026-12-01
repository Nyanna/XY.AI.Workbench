use crate::b::event_error::EventError;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WriteError {
    /// `tokens` exceeds 65_535.
    TokensOutOfRange { tokens: u32 },
    /// `tokens` exceeds the class limit of the view.
    TokensExceedClass { tokens: u32, max: u32 },
    /// The cursor reached `slot_count`.
    NoFreeSlot,
    /// Transfer event not complete yet (`commit` only); the reservation stays valid.
    NotReady,
    /// The reservation belongs to another writer.
    ForeignReservation,
    /// The slot is not in the reserved state (committed, queued or discarded).
    NotReserved { slot: SlotKernel },
    /// `CentroidId` equals `u32::MAX`.
    InvalidCentroid,
    /// Rebuild refused: reserved or queued commits are still open.
    Busy,
    /// Rebuild target has a different class/dim/dtype or too few slots.
    RebuildTarget,
    /// Event failure during `commit`; the reservation stays valid.
    Event(EventError),
    Slot(SlotError),
}

#[cfg(test)]
#[path = "test/write_error.rs"]
mod tests;
