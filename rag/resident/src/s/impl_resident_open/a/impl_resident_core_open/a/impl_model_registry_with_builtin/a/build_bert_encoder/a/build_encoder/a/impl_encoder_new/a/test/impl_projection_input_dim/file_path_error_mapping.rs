use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::b_::B;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_bytes_projection::f32_bytesProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::temp_file_projection::temp_fileProjection;
use std::convert::Into;
use std::fs::remove_file;

#[test]
fn file_path_error_mapping() {
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "I64", &[2, 3], vec![0; 48]),
            specProjection("proj.bias", "F32", &[2], f32_bytesProjection(&B)),
        ],
    );
    let path = temp_fileProjection(&bytes);
    let l = layerProjection("proj.weight");
    assert_eq!(
        Projection::from_file(& path, & l, 3, 2).unwrap_err(),
        ProjectionError::IncompatibleDType { tensor : "proj.weight".into(), dtype : "I64"
        .into() }
    );
    assert!(
        matches!(Projection::from_file(& path, & layerProjection("nope.weight"), 3, 2)
        .unwrap_err(), ProjectionError::WeightNameMismatch { .. })
    );
    assert!(
        matches!(Projection::from_file(& path, & l, 2, 3).unwrap_err(),
        ProjectionError::IncompatibleShape { .. })
    );
    remove_file(&path).unwrap();
}
