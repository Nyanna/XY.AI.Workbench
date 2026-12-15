use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::seq_encoder_build::SEQEncoderBuild;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::config_json_encoder::config_jsonEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::weights_encoder::weightsEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::write_safetensors_encoder::write_safetensorsEncoder;
use std::option::Option;
use std::string::ToString;
use std::vec::Vec;
use std::fs::write;

pub(crate) fn fixture_withEncoder(omit: Option<&str>, extra: &[(&str, Vec<usize>)]) -> FixtureEncoder {
    let dir = TestDirEncoderBuild::new();
    write(dir.0.join("config.json"), config_jsonEncoder().to_string()).unwrap();
    write_safetensorsEncoder(&dir.0.join("model.safetensors"), &weightsEncoder(omit, extra));
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENEncoderBuild;
    desc.max_seq_len = SEQEncoderBuild;
    FixtureEncoder { _dir: dir, desc }
}
