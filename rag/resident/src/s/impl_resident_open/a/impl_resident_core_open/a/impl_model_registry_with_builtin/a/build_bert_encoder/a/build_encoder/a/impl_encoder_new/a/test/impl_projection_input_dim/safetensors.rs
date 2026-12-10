#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::tensor_spec::TensorSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::raw_file::raw_file;
use std::vec::Vec;

pub(crate) fn safetensors(specs: &[TensorSpec]) -> Vec<u8> {
    let mut entries = Vec::new();
    let mut data = Vec::new();
    for s in specs {
        let begin = data.len();
        data.extend_from_slice(&s.data);
        entries
            .push(
                format!(
                    "\"{}\":{{\"dtype\":\"{}\",\"shape\":{:?},\"data_offsets\":[{},{}]}}",
                    s.name, s.dtype, s.shape, begin, data.len()
                ),
            );
    }
    let header = format!("{{{}}}", entries.join(","));
    raw_file(&header, &data)
}
