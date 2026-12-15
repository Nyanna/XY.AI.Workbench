use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::c::model_descriptor::ModelDescriptor;
use std::clone::Clone;
use std::string::ToString;

pub(crate) fn custom_descriptor(fx: &FixtureModel) -> ModelDescriptor {
    let mut desc = fx.desc.clone();
    desc.architecture = "custom".to_string();
    desc
}
