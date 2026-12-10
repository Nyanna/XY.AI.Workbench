use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::temp_file_projection::temp_fileProjection;
use std::mem::drop;

#[test]
fn from_file_matches_from_bytes() {
    let bytes = f32_model(true);
    let path = temp_fileProjection(&bytes);
    let from_file = Projection::from_file(&path, &layerProjection("proj.weight"), 3, 2).unwrap();
    let from_bytes = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(from_file, from_bytes);
    let file = WeightFile::open(&path).unwrap();
    let from_mapped = Projection::from_weight_file(&file, &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    drop(file);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(from_mapped, from_bytes);
}
