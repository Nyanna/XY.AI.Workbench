use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;

impl TestOpChain {
    pub(crate) fn new(index: usize) -> Self {
        Self {
            index,
            requirements: ResourceRequirements::new(
                ResourceKind::Encoder,
                ExecutionEnvironment::Any,
            ),
        }
    }
}
