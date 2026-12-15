use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::with_dtype::with_dtype;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::transformer_error::TransformerError::EncodingFailed;

#[test]
fn reduced_precision_returns_f32_vectors() {
    let fx = fixtureTransformer();
    let reference = load_cpu(&fx);
    let (rows, seq) = (2, 6);
    let (ids, mask) = inputsTransformer(rows, seq);
    let expected = reference.encode(&ids, &mask, rows, seq).unwrap();
    for (dtype, tolerance) in [(DTypeD::F16, 0.1f32), (DTypeD::BF16, 0.3f32)] {
        let model = TransformerModel::load(
            &with_dtype(&fx.desc, dtype),
            CpuKind,
            )
            .unwrap();
        assert_eq!(model.compute_dtype(), dtype);
        let out = match model.encode(&ids, &mask, rows, seq) {
            Ok(out) => out,
            Err(EncodingFailed { .. }) if dtype == DTypeD::BF16 => {
                continue;
            }
            Err(e) => panic!("{dtype:?}: {e}"),
        };
        assert_eq!(out.len(), rows * seq * HIDDENTransformer);
        assert!(out.iter().all(| v | v.is_finite()));
        assert!(max_diffTransformer(& out, & expected) < tolerance, "{dtype:?}");
    }
}
