use crate::a::execution_environment::ExecutionEnvironment;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::meta::Meta;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::resource_kind::ResourceKind::Encoder;

pub(crate) fn meta(environment: ExecutionEnvironment, id: u32) -> Meta {
    Meta(ResourceRequirements::new(Encoder, environment), id)
}
