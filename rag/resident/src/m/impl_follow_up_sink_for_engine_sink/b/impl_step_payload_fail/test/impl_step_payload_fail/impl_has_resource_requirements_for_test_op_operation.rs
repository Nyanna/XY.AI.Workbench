use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;

impl HasResourceRequirements for TestOpOperation {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
