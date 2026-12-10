#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::b_::B;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_bytes_projection::f32_bytesProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use std::vec::Vec;

#[test]
fn zero_dimensions_follow_shape_rules() {
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 0], vec![]),
            specProjection("proj.bias", "F32", &[2], f32_bytesProjection(&B)),
        ],
    );
    let p = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 0, 2).unwrap();
    assert_eq!(
        p.apply(& [vec![], vec![]]).unwrap(), vec![vec![10.0, 20.0], vec![10.0, 20.0]]
    );
    let bytes = safetensors(&[specProjection("proj.weight", "F32", &[0, 3], vec![])]);
    let p = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 0).unwrap();
    assert_eq!(p.apply(& [vec![1.0, 2.0, 3.0]]).unwrap(), vec![Vec::< f32 >::new()]);
    let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 1).unwrap_err();
    assert!(matches!(err, ProjectionError::IncompatibleShape { .. }));
}
