use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::hidden_model::HIDDENModel;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::seq_model::SEQModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::test_dir_model::TestDirModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::config_json_model::config_jsonModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::weights_model::weightsModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::write_safetensors_model::write_safetensorsModel;
use std::string::ToString;

pub(crate) fn fixtureModel() -> FixtureModel {
    let dir = TestDirModel::new();
    std::fs::write(dir.0.join("config.json"), config_jsonModel().to_string()).unwrap();
    write_safetensorsModel(&dir.0.join("model.safetensors"), &weightsModel());
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DType::F32);
    desc.dimension = HIDDENModel;
    desc.max_seq_len = SEQModel;
    FixtureModel { _dir: dir, desc }
}
