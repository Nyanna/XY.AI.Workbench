use crate::a::centroid_id::CentroidId;
use crate::d::compaction_plan::CompactionPlan;
use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::c::slot_move::SlotMove;
use crate::a::slot_states::SlotStates;
use crate::e::writer_state::WriterState;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

impl SegmentWriter {
    pub(crate) fn plan_locked(&self, st: &WriterState) -> CompactionPlan {
        let mut moves: Vec<SlotMove> = Vec::new();
        for (word_idx, word) in self.states.snapshot_words().into_iter().enumerate() {
            let mut bits = word;
            while bits != 0 {
                let idx = word_idx * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let slot = SlotKernel(idx as u32);
                let Some(entry) = self.assignment.lookup(slot) else {
                    continue;
                };
                let Ok(meta) = self.states.meta(slot) else {
                    continue;
                };
                moves
                    .push(SlotMove {
                        from: slot,
                        to: SlotKernel(moves.len() as u32),
                        entry,
                        tokens: meta.tokens,
                        centroid: self.centroid_at(idx),
                    });
            }
        }
        let reclaimed_slots = st.cursor.saturating_sub(moves.len() as u32);
        CompactionPlan {
            moves,
            reclaimed_slots,
        }
    }
}
