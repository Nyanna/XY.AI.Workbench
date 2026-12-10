use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::raw_file::raw_file;

#[test]
fn huge_shape_does_not_panic_or_allocate() {
    let header = r#"{"proj.weight":{"dtype":"F32","shape":[18446744073709551615,18446744073709551615],"data_offsets":[0,0]}}"#;
    let err = Projection::from_bytes(
        &raw_file(header, &[]),
        &layerProjection("proj.weight"),
        usize::MAX,
        usize::MAX,
        )
        .unwrap_err();
    assert!(matches!(err, ProjectionError::Load { .. }));
}
