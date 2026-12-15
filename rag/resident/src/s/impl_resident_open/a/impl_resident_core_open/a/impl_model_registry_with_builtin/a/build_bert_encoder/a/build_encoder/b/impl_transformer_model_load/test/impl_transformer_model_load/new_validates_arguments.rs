use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::hidden_encoder::HIDDENEncoder;
use crate::a::normalization::Normalization;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::out::OUT;
use crate::a::pooling::Pooling;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_encoder::TestDirEncoder;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::load_model::load_model;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::projection_fn::projection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::safetensors_bytes::safetensors_bytes;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;

#[test]
fn new_validates_arguments() {
    let (_d, model) = load_model();
    for dt in [DType::U8, DType::U32, DType::I64] {
        let r = Encoder::new(model.clone(), None, Mean, Normalization::L2, dt);
        assert!(matches!(r, Err(EncoderError::Incompatible { .. })));
    }
    let bad = Arc::new(
        Projection::from_bytes(
                &safetensors_bytes(&[("p".to_string(), vec![2, 3], vec![0.0; 6])]),
                &ProjectionLayer {
                    tensor_name: "p".to_string(),
                },
                3,
                2,
            )
            .unwrap(),
    );
    let r = Encoder::new(
        model.clone(),
        Some(bad),
        Mean,
        Normalization::L2,
        DType::F32,
    );
    assert!(matches!(r, Err(EncoderError::Incompatible { .. })));
    let e = Encoder::new(
            model.clone(),
            None,
            Mean,
            Normalization::L2,
            DType::F16,
        )
        .unwrap();
    assert_eq!(e.output_dim(), HIDDENEncoder);
    assert_eq!(e.storage_dtype(), DType::F16);
    let p = Encoder::new(
            model,
            Some(projection()),
            PerToken,
            Normalization::None,
            DType::BF16,
        )
        .unwrap();
    assert_eq!(p.output_dim(), OUT);
}
