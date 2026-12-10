use crate::f::has_resource_requirements::HasResourceRequirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::meta::Meta;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for Meta {
    fn resource_requirements(&self) -> &ResourceRequirements {
        &self.0
    }
}
