use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::ram::ram;

pub(crate) fn floats(v: &[f32]) -> StepOutput {
    ram(RamData::Floats(v.to_vec()))
}
