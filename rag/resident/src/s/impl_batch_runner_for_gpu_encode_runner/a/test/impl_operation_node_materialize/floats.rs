use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::ram::ram;
use crate::d::ram_data::RamData::Floats;

pub(crate) fn floats(v: &[f32]) -> StepOutput {
    ram(Floats(v.to_vec()))
}
