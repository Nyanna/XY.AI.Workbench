use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;

impl HasResourceRequirements for TestOpOperation {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
