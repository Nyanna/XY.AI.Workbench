use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use crate::e::writer_state::WriterState;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

/// Write path of one segment.
pub(crate) struct SegmentWriter {
    pub(crate) id: u64,
    pub(crate) view: SegmentView,
    pub(crate) state: Mutex<WriterState>,
    pub(crate) states: Arc<SlotStates>,
    pub(crate) assignment: Arc<SlotAssignment>,
    pub(crate) replaced: RwLock<HashMap<u32, EntryRef>>,
    pub(crate) write_nos: Vec<AtomicU64>,
    pub(crate) centroids: Vec<AtomicU32>,
}

#[cfg(test)]
#[path = "test/segment_writer.rs"]
mod tests;
