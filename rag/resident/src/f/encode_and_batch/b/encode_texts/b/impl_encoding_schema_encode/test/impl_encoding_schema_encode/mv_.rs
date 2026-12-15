use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mask_encoding::MASKEncoding;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::string::ToString;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;

pub(crate) fn mv(query_len: usize, document_len: usize) -> EncodingSchema {
    MultiVector(MultiVectorSchema {
        query_marker: "Q".to_string(),
        document_marker: "P".to_string(),
        max_query_len: query_len,
        max_document_len: document_len,
        mask_token_id: MASKEncoding,
    })
}
