use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::w_projection::WProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_bytes_projection::f32_bytesProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::temp_file_projection::temp_fileProjection;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::projection_error::ProjectionError::Load;
use std::env::temp_dir;
use std::fs::remove_file;

#[test]
fn from_file_load_errors_carry_the_path() {
    let missing = temp_dir().join("projection_layer_missing_file.safetensors");
    match Projection::from_file(&missing, &layerProjection("proj.weight"), 3, 2).unwrap_err() {
        Load { path, reason } => {
            assert_eq!(path.as_deref(), Some(missing.as_path()));
            assert!(! reason.is_empty());
        }
        other => panic!("unexpected {other:?}"),
    }
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("other", "F64", &[1], vec![0; 8]),
        ],
    );
    let path = temp_fileProjection(&bytes);
    let err = Projection::from_file(&path, &layerProjection("proj.weight"), 3, 2).unwrap_err();
    assert!(matches!(err, ProjectionError::Load { path : Some(_), .. }));
    assert!(err.to_string().starts_with("Load-Error: "));
    remove_file(&path).unwrap();
}
