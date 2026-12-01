use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::a::multi_vector_schema::MultiVectorSchema;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncEncoding() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<MultiVectorSchema>();
    assert_send_sync::<EncodingSchema>();
    assert_send_sync::<EncodedSequence>();
    assert_send_sync::<EncodingError>();
}
