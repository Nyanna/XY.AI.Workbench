use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

/// Valid bits and token counts of one segment.
pub(crate) struct SlotStates {
    pub(crate) words: Vec<AtomicU64>,
    pub(crate) tokens: Vec<AtomicU32>,
    pub(crate) slot_count: u32,
    pub(crate) max_tokens: u32,
}
