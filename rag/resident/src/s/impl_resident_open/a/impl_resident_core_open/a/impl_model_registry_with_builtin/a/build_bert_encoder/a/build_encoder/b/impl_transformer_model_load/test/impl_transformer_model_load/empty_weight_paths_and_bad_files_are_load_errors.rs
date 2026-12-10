#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn empty_weight_paths_and_bad_files_are_load_errors() {
    let mut fx = fixtureTransformer();
    let good = fx.desc.weight_paths.clone();
    fx.desc.weight_paths.clear();
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
    fx.desc.weight_paths = vec![good[0].with_file_name("absent.safetensors")];
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
    let broken = good[0].with_file_name("broken.safetensors");
    std::fs::write(&broken, [1u8, 2, 3]).unwrap();
    fx.desc.weight_paths = vec![broken];
    assert!(
        matches!(TransformerModel::load(& fx.desc, DeviceClass::Cpu),
        Err(TransformerError::Load { .. }))
    );
}
