use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::a::slot_states::SlotStates;
use std::iter::Iterator;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;

impl SlotStates {
    pub(crate) fn new(view: &SegmentView) -> SlotStates {
        let slot_count = view.slot_count();
        let word_count = (slot_count as usize).div_ceil(64);
        SlotStates {
            words: (0..word_count).map(|_| AtomicU64::new(0)).collect(),
            tokens: (0..slot_count).map(|_| AtomicU32::new(0)).collect(),
            slot_count,
            max_tokens: view.class().max_tokens(),
        }
    }
}
