use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::job_meta::JobMeta;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for JobMeta {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
