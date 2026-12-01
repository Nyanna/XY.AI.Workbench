use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_requirements::ResourceRequirements;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;

impl HasResourceRequirements for TestMetaLane {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
