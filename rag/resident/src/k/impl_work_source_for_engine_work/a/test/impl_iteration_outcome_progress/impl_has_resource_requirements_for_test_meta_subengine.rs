use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;

impl HasResourceRequirements for TestMetaSubengine {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirementsSubengine
    }
}
