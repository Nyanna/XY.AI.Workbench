use crate::a::execution_environment::ExecutionEnvironment;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::meta::Meta;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;

pub(crate) fn meta(environment: ExecutionEnvironment, id: u32) -> Meta {
    Meta(ResourceRequirements::new(ResourceKind::Encoder, environment), id)
}
