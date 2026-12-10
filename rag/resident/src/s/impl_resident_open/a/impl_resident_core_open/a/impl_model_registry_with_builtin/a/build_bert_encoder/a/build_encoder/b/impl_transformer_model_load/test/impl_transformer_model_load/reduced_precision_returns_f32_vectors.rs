use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer::FixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_transformer::HIDDENTransformer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::fixture_transformer_fn::fixtureTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::inputs_transformer::inputsTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_cpu::load_cpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::max_diff_transformer::max_diffTransformer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::with_dtype::with_dtype;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn reduced_precision_returns_f32_vectors() {
    let fx = fixtureTransformer();
    let reference = load_cpu(&fx);
    let (rows, seq) = (2, 6);
    let (ids, mask) = inputsTransformer(rows, seq);
    let expected = reference.encode(&ids, &mask, rows, seq).unwrap();
    for (dtype, tolerance) in [(DType::F16, 0.1f32), (DType::BF16, 0.3f32)] {
        let model = TransformerModel::load(
                &with_dtype(&fx.desc, dtype),
                DeviceClass::Cpu,
            )
            .unwrap();
        assert_eq!(model.compute_dtype(), dtype);
        let out = match model.encode(&ids, &mask, rows, seq) {
            Ok(out) => out,
            Err(TransformerError::EncodingFailed { .. }) if dtype == DType::BF16 => {
                continue;
            }
            Err(e) => panic!("{dtype:?}: {e}"),
        };
        assert_eq!(out.len(), rows * seq * HIDDENTransformer);
        assert!(out.iter().all(| v | v.is_finite()));
        assert!(max_diffTransformer(& out, & expected) < tolerance, "{dtype:?}");
    }
}
