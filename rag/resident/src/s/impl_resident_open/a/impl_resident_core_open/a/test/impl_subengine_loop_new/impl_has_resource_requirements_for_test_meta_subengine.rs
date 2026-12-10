use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;

impl HasResourceRequirements for TestMetaSubengine {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirementsSubengine
    }
}
