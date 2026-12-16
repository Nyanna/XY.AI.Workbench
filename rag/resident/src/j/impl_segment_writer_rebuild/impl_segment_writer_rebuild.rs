use crate::d::write_error::WriteError::Busy;
use crate::d::write_error::WriteError::RebuildTarget;
use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::d::compaction_plan::CompactionPlan;
use crate::a::d_type_d::DTypeD;
use crate::b::entry_ref::EntryRef;
use crate::c::pending_slot::PendingSlot;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_class::SlotClass;
use crate::a::slot_kernel::SlotKernel;
use crate::c::slot_move::SlotMove;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl SegmentWriter {
    /// Creates a writer for `new_view` holding one reservation per surviving slot.
    pub(crate) fn rebuild(
        &self,
        new_view: SegmentView,
        new_device_base: Addr,
    ) -> Result<(SegmentWriter, Vec<(SlotKernel, Reservation)>), WriteError> {
        let mut st = self.lock();
        Self::sweep_expired(&mut st, true);
        if !st.pending.is_empty() {
            return Err(Busy);
        }
        let plan = self.plan_locked(&st);
        let fits = new_view.class() == self.view.class()
            && new_view.dim() == self.view.dim() && new_view.dtype() == self.view.dtype()
            && new_view.slot_count() as usize >= plan.moves.len();
        if !fits {
            return Err(RebuildTarget);
        }
        let writer = SegmentWriter::new(new_view, new_device_base)?;
        let mut reservations = Vec::with_capacity(plan.moves.len());
        for m in &plan.moves {
            let res = writer.reserve(m.entry, m.tokens, m.centroid)?;
            reservations.push((m.from, res));
        }
        Ok((writer, reservations))
    }
}
