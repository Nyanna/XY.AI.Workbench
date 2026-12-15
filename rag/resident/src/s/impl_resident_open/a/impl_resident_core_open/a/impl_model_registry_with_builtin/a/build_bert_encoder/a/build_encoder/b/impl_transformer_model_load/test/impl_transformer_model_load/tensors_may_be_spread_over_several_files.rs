use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::seq_transformer::SEQTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_transformer::TestDirTransformer;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::config_json_transformer::config_jsonTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::weights_transformer::weightsTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::write_safetensors_transformer::write_safetensorsTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::None;
use std::string::ToString;
use crate::a::device_kind::DeviceKind::CpuKind;
use std::fs::write;

#[test]
fn tensors_may_be_spread_over_several_files() {
    let dir = TestDirTransformer::new();
    write(dir.0.join("config.json"), config_jsonTransformer().to_string()).unwrap();
    let all = weightsTransformer("", None);
    let (first, second) = all.split_at(all.len() / 2);
    write_safetensorsTransformer(&dir.0.join("a.safetensors"), first);
    write_safetensorsTransformer(&dir.0.join("b.safetensors"), second);
    let mut desc = ModelDescriptor::e5_small_default(&dir.0, DTypeD::F32);
    desc.dimension = HIDDENTransformer;
    desc.max_seq_len = SEQTransformer;
    desc.weight_paths = vec![dir.0.join("a.safetensors"), dir.0.join("b.safetensors")];
    let split = TransformerModel::load(&desc, CpuKind).unwrap();
    let single = load_cpu(&fixtureTransformer());
    let (ids, mask) = inputsTransformer(2, 5);
    let a = split.encode(&ids, &mask, 2, 5).unwrap();
    let b = single.encode(&ids, &mask, 2, 5).unwrap();
    assert!(max_diffTransformer(& a, & b) < 1e-6);
}
