use crate::c::encoder::Encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::hidden_model::HIDDENModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;

#[test]
fn builtin_bert_loads_on_cpu() {
    let fx = fixtureModel();
    let loaded = ModelRegistry::with_builtin()
        .load_encoder(&fx.desc, DeviceClass::Cpu)
        .ok()
        .unwrap();
    assert_eq!(loaded.encoder().output_dim(), HIDDENModel);
    assert_eq!(loaded.descriptor(), & fx.desc);
}
