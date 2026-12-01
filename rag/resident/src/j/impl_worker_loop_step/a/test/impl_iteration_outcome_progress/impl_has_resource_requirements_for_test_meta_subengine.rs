use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;

impl HasResourceRequirements for TestMetaSubengine {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirementsSubengine
    }
}
