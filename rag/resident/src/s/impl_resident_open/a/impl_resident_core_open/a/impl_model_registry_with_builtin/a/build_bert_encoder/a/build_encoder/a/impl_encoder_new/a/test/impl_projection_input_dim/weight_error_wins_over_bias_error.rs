use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use std::cmp::PartialEq;

#[test]
fn weight_error_wins_over_bias_error() {
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "I64", &[2, 3], vec![0; 48]),
            specProjection("proj.bias", "F32", &[5], vec![0; 20]),
        ],
    );
    let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2).unwrap_err();
    assert!(
        matches!(err, ProjectionError::IncompatibleDType { ref tensor, .. } if tensor ==
        "proj.weight")
    );
}
