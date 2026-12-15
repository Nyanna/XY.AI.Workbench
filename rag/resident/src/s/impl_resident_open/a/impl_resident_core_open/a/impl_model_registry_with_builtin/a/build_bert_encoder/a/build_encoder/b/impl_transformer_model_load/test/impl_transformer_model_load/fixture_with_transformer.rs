use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::seq_transformer::SEQTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_transformer::TestDirTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::weights_transformer::weightsTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::write_safetensors_transformer::write_safetensorsTransformer;
use std::option::Option;
use std::string::ToString;
use serde_json::Value;
use std::fs::write;

pub(crate) fn fixture_withTransformer(
    prefix: &str,
    omit: Option<&str>,
    config: &Value,
) -> FixtureTransformer {
    let dir = TestDirTransformer::new();
    write(dir.0.join("config.json"), config.to_string()).unwrap();
    write_safetensorsTransformer(&dir.0.join("model.safetensors"), &weightsTransformer(prefix, omit));
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENTransformer;
    desc.max_seq_len = SEQTransformer;
    FixtureTransformer { _dir: dir, desc }
}
