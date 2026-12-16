use crate::c::slot_error::SlotError::Addr;
use crate::c::slot_error::SlotError::EntryAlreadyBound;
use crate::c::slot_error::SlotError::InvalidClass;
use crate::c::slot_error::SlotError::InvalidDimension;
use crate::c::slot_error::SlotError::RegionTooSmall;
use crate::c::slot_error::SlotError::SlotOccupied;
use crate::c::slot_error::SlotError::SlotOutOfRange;
use crate::c::slot_error::SlotError::SlotSizeOverflow;
use crate::c::slot_error::SlotError::TokensExceedClass;
use crate::c::slot_error::SlotError::TooManyTokens;
use crate::c::slot_error::SlotError::UnsupportedDType;
use crate::c::slot_error::SlotError::ValueCountMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::a::max_class_tokens::MAX_CLASS_TOKENS;
use crate::c::slot_error::SlotError;
use std::fmt;

impl Display for SlotError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidClass { max_tokens } => {
                write!(
                    f,
                    "invalid slot class: {max_tokens} tokens (allowed 1..={MAX_CLASS_TOKENS})"
                )
            }
            InvalidDimension => {
                write!(f, "embedding dimension must be non-zero")
            }
            SlotSizeOverflow => write!(f, "slot size does not fit into u32"),
            RegionTooSmall { needed, available } => {
                write!(f, "region too small: need {needed} bytes, have {available}")
            }
            SlotOutOfRange { slot, count } => {
                write!(f, "slot {slot} out of range (count {count})")
            }
            UnsupportedDType { dtype } => {
                write!(f, "unsupported dtype for slot encoding: {dtype:?}")
            }
            TooManyTokens { tokens, max } => {
                write!(f, "too many tokens: {tokens} (max {max})")
            }
            ValueCountMismatch { expected, got } => {
                write!(f, "value count mismatch: expected {expected}, got {got}")
            }
            TokensExceedClass { tokens, max } => {
                write!(f, "token count {tokens} exceeds class maximum {max}")
            }
            SlotOccupied { slot, entry } => {
                write!(
                    f, "slot {slot} already bound to entry {} section {}", entry.entry.0,
                    entry.section
                )
            }
            EntryAlreadyBound { entry, slot } => {
                write!(
                    f, "entry {} section {} already bound to slot {slot}", entry.entry.0,
                    entry.section
                )
            }
            Addr(e) => write!(f, "address layout error: {e}"),
        }
    }
}
