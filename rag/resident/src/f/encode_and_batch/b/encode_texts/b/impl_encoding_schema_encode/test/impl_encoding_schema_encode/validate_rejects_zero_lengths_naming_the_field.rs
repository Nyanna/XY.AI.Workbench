use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mv_::mv;
use std::result::Result::Ok;
use crate::a::encoding_error::EncodingError::InvalidSchema;

#[test]
fn validate_rejects_zero_lengths_naming_the_field() {
    assert_eq!(EncodingSchema::Prefix.validate(), Ok(()));
    assert_eq!(mv(1, 1).validate(), Ok(()));
    match mv(0, 4).validate().unwrap_err() {
        InvalidSchema { reason } => {
            assert!(reason.contains("max_query_len"))
        }
        other => panic!("unexpected {other:?}"),
    }
    match mv(4, 0).validate().unwrap_err() {
        InvalidSchema { reason } => {
            assert!(reason.contains("max_document_len"))
        }
        other => panic!("unexpected {other:?}"),
    }
}
