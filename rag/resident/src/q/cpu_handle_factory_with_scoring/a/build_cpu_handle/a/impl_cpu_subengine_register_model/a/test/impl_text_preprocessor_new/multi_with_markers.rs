use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::mask_text::MASKText;
use crate::a::multi_vector_schema::MultiVectorSchema;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;
use std::string::ToString;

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
