#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
use std::vec::Vec;

pub(crate) fn specProjection(
    name: &'static str,
    dtype: &'static str,
    shape: &[usize],
    data: Vec<u8>,
) -> TensorSpec {
    TensorSpec {
        name,
        dtype,
        shape: shape.to_vec(),
        data,
    }
}
