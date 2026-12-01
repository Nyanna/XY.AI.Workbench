use crate::a::d_type::DType;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::hidden_model::HIDDENModel;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::seq_model::SEQModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::config_json_model::config_jsonModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::weights_model::weightsModel;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::write_safetensors_model::write_safetensorsModel;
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
