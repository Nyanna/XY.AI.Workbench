use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::transformer_error::TransformerError::Load;

#[test]
fn unreadable_config_is_a_load_error() {
    let mut fx = fixtureTransformer();
    fx.desc.config_path = fx.desc.config_path.with_file_name("missing.json");
    match TransformerModel::load(&fx.desc, CpuKind) {
        Err(Load { reason }) => {
            assert!(reason.contains("missing.json"))
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
