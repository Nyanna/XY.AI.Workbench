use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::transformer_error::TransformerError::Incompatible;

#[test]
fn wrong_hidden_size_is_incompatible() {
    let mut fx = fixtureTransformer();
    fx.desc.dimension = 24;
    match TransformerModel::load(&fx.desc, CpuKind) {
        Err(Incompatible { reason }) => {
            assert!(reason.contains("16") && reason.contains("24"), "{reason}");
        }
        other => panic!("unexpected: {:?}", other.err()),
    }
}
