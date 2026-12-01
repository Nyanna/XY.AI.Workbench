use crate::d::compaction_plan::CompactionPlan;
use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;

impl SegmentWriter {
    /// Snapshot plan: all valid slots in ascending order, packed densely onto `0..n`.
    pub(crate) fn compaction_plan(&self) -> CompactionPlan {
        let st = self.lock();
        self.plan_locked(&st)
    }
}
