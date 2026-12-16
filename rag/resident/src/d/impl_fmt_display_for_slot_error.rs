use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::a::max_class_tokens::MAX_CLASS_TOKENS;
use crate::c::slot_error::SlotError;
use std::fmt;

impl fmt::Display for SlotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SlotError::InvalidClass { max_tokens } => {
                write!(
                    f,
                    "invalid slot class: {max_tokens} tokens (allowed 1..={MAX_CLASS_TOKENS})"
                )
            }
            SlotError::InvalidDimension => {
                write!(f, "embedding dimension must be non-zero")
            }
            SlotError::SlotSizeOverflow => write!(f, "slot size does not fit into u32"),
            SlotError::RegionTooSmall { needed, available } => {
                write!(f, "region too small: need {needed} bytes, have {available}")
            }
            SlotError::SlotOutOfRange { slot, count } => {
                write!(f, "slot {slot} out of range (count {count})")
            }
            SlotError::UnsupportedDType { dtype } => {
                write!(f, "unsupported dtype for slot encoding: {dtype:?}")
            }
            SlotError::TooManyTokens { tokens, max } => {
                write!(f, "too many tokens: {tokens} (max {max})")
            }
            SlotError::ValueCountMismatch { expected, got } => {
                write!(f, "value count mismatch: expected {expected}, got {got}")
            }
            SlotError::TokensExceedClass { tokens, max } => {
                write!(f, "token count {tokens} exceeds class maximum {max}")
            }
            SlotError::SlotOccupied { slot, entry } => {
                write!(
                    f, "slot {slot} already bound to entry {} section {}", entry.entry.0,
                    entry.section
                )
            }
            SlotError::EntryAlreadyBound { entry, slot } => {
                write!(
                    f, "entry {} section {} already bound to slot {slot}", entry.entry.0,
                    entry.section
                )
            }
            SlotError::Addr(e) => write!(f, "address layout error: {e}"),
        }
    }
}
