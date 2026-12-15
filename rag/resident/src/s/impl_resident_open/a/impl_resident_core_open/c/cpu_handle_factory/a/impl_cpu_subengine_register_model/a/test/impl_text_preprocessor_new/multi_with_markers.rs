use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::mask_text::MASKText;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::string::ToString;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;

pub(crate) fn multi_with_markers(
    query_marker: &str,
    document_marker: &str,
    max_query_len: usize,
    max_document_len: usize,
) -> EncodingSchema {
    MultiVector(MultiVectorSchema {
        query_marker: query_marker.to_string(),
        document_marker: document_marker.to_string(),
        max_query_len,
        max_document_len,
        mask_token_id: MASKText,
    })
}
