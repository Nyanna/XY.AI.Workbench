use crate::a::centroid_id::CentroidId;
use crate::f::segment_writer::SegmentWriter;
use crate::c::slot_error::SlotError;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Relaxed;

impl SegmentWriter {
    pub(crate) fn slot_info(&self, slot: SlotKernel) -> Result<SlotInfo, WriteError> {
        let meta = self.states.meta(slot)?;
        let idx = slot.0 as usize;
        Ok(SlotInfo {
            valid: meta.valid,
            tokens: meta.tokens,
            write_no: self.write_nos[idx].load(Relaxed),
            centroid: self.centroid_at(idx),
        })
    }
}
