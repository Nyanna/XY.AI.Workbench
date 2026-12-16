use crate::a::d_type_d::DTypeD;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::a::encode_slot::encode_slot;
use std::result::Result;
use std::vec::Vec;

impl SegmentView {
    pub(crate) fn encode_slot(
        &self,
        tokens: usize,
        values: &[f32],
    ) -> Result<Vec<u8>, SlotError> {
        encode_slot(self.class, self.dim, self.dtype, tokens, values)
    }
}

#[cfg(test)]
#[path = "test/impl_segment_view_encode_slot.rs"]
mod tests;
