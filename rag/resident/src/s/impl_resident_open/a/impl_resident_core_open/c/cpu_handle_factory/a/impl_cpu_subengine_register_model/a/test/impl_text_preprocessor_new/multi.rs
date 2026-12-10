use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::multi_with_markers::multi_with_markers;

pub(crate) fn multi(query_len: usize) -> EncodingSchema {
    multi_with_markers("Q", "P", query_len, 16)
}
