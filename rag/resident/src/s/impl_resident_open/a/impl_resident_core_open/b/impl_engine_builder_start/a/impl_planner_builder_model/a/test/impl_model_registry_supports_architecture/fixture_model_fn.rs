use std::fs::write;
use crate::a::d_type_d::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::hidden_model::HIDDENModel;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::seq_model::SEQModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::config_json_model::config_jsonModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::weights_model::weightsModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::write_safetensors_model::write_safetensorsModel;
use std::string::ToString;

pub(crate) fn fixtureModel() -> FixtureModel {
    let dir = TestDirModel::new();
    write(dir.0.join("config.json"), config_jsonModel().to_string()).unwrap();
    write_safetensorsModel(&dir.0.join("model.safetensors"), &weightsModel());
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENModel;
    desc.max_seq_len = SEQModel;
    FixtureModel { _dir: dir, desc }
}
