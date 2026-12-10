use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::ram::ram;

pub(crate) fn floats(v: &[f32]) -> StepOutput {
    ram(RamData::Floats(v.to_vec()))
}
