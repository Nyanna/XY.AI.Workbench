use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::with_dtype::with_dtype;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::transformer_error::TransformerError::Incompatible;

#[test]
fn non_float_dtype_is_incompatible() {
    let fx = fixtureTransformer();
    for dtype in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        let desc = with_dtype(&fx.desc, dtype);
        match TransformerModel::load(&desc, CpuKind) {
            Err(Incompatible { reason }) => {
                assert!(reason.contains(& format!("{dtype:?}")), "{reason}");
            }
            other => panic!("unexpected: {:?}", other.err()),
        }
    }
}
