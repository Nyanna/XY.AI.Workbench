use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::safetensors::safetensors;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::spec_projection::specProjection;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::u16_bytes::u16_bytes;

#[test]
fn from_bytes_f16_and_bf16() {
    let f16w = u16_bytes(&[0x3c00, 0x4000, 0x4200, 0x4400, 0x4500, 0x4600]);
    let bf16w = u16_bytes(&[0x3f80, 0x4000, 0x4040, 0x4080, 0x40a0, 0x40c0]);
    let f16b = u16_bytes(&[0x4900, 0x4d00]);
    let bf16b = u16_bytes(&[0x4120, 0x41a0]);
    let a = safetensors(
        &[
            specProjection("proj.weight", "F16", &[2, 3], f16w),
            specProjection("proj.bias", "F16", &[2], f16b),
        ],
    );
    let b = safetensors(
        &[
            specProjection("proj.weight", "BF16", &[2, 3], bf16w),
            specProjection("proj.bias", "BF16", &[2], bf16b),
        ],
    );
    let reference = Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(
        Projection::from_bytes(& a, & layerProjection("proj.weight"), 3, 2).unwrap(), reference
    );
    assert_eq!(
        Projection::from_bytes(& b, & layerProjection("proj.weight"), 3, 2).unwrap(), reference
    );
}
