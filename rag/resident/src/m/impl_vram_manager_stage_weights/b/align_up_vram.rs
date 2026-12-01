use crate::m::impl_vram_manager_stage_weights::a::weight_align::WEIGHT_ALIGN;
use std::option::Option;

pub(crate) fn align_upVram(value: u64) -> Option<u64> {
    value.checked_add(WEIGHT_ALIGN - 1).map(|v| v & !(WEIGHT_ALIGN - 1))
}
