use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_chain::TestOpChain;

impl HasResourceRequirements for TestOpChain {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
