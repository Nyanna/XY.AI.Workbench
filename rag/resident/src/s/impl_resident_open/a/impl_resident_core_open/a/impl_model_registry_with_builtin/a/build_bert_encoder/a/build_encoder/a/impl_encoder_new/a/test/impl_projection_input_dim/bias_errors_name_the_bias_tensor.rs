use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::w_projection::WProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_bytes_projection::f32_bytesProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use std::convert::Into;

#[test]
fn bias_errors_name_the_bias_tensor() {
    let bad_shape = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("proj.bias", "F32", &[3], f32_bytesProjection(&[1.0, 2.0, 3.0])),
        ],
    );
    assert_eq!(
        Projection::from_bytes(& bad_shape, & layerProjection("proj.weight"), 3, 2).unwrap_err(),
        ProjectionError::IncompatibleShape { tensor : "proj.bias".into(), actual :
        vec![3], expected : vec![2], }
    );
    let bad_dtype = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("proj.bias", "I64", &[2], vec![0; 16]),
        ],
    );
    assert_eq!(
        Projection::from_bytes(& bad_dtype, & layerProjection("proj.weight"), 3, 2).unwrap_err(),
        ProjectionError::IncompatibleDType { tensor : "proj.bias".into(), dtype : "I64"
        .into() }
    );
}
