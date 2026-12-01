use crate::b::stamp_signal::StampSignal;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

/// In-memory index over a contiguous blob; `None` marks a removed entry.
pub(crate) struct MemSource {
    pub(crate) vectors: Vec<Option<Vec<u8>>>,
    pub(crate) blob: Vec<u8>,
    pub(crate) starts: Vec<usize>,
    pub(crate) ranged: bool,
    pub(crate) signal: Arc<StampSignal>,
}
