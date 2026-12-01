use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_op_chain::TestOpChain;

impl HasResourceRequirements for TestOpChain {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
