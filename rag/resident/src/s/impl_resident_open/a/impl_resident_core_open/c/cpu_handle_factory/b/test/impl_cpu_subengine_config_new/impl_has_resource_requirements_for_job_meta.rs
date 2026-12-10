use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::job_meta::JobMeta;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for JobMeta {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.requirements
    }
}
