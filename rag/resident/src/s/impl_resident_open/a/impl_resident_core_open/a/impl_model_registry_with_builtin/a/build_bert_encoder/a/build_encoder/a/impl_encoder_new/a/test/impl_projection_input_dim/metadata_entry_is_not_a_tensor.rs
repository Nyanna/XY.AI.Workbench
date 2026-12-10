use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::raw_file::raw_file;

#[test]
fn metadata_entry_is_not_a_tensor() {
    let header = r#"{"__metadata__":{"format":"pt"}}"#;
    let err = Projection::from_bytes(
        &raw_file(header, &[]),
        &layerProjection("__metadata__"),
        1,
        1,
        )
        .unwrap_err();
    assert!(matches!(err, ProjectionError::WeightNameMismatch { .. }));
}
