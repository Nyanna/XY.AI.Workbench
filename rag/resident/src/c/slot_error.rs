use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::d_type_d::DTypeD;
use crate::b::entry_ref::EntryRef;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SlotError {
    InvalidClass { max_tokens: u32 },
    InvalidDimension,
    SlotSizeOverflow,
    RegionTooSmall { needed: u64, available: u64 },
    SlotOutOfRange { slot: u32, count: u32 },
    UnsupportedDType { dtype: DTypeD },
    TooManyTokens { tokens: usize, max: usize },
    ValueCountMismatch { expected: usize, got: usize },
    TokensExceedClass { tokens: u32, max: u32 },
    SlotOccupied { slot: u32, entry: EntryRef },
    EntryAlreadyBound { entry: EntryRef, slot: u32 },
    Addr(AddrLayoutError),
}

#[cfg(test)]
#[path = "test/slot_error.rs"]
mod tests;
