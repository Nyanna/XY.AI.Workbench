use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_encoding::loadedEncoding;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mv_::mv;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;

#[test]
fn encode_is_deterministic() {
    let t = loadedEncoding(32);
    let schema = mv(6, 5);
    let a = schema.encode(&t, "hello world", Query).unwrap();
    let b = schema.encode(&t, "hello world", Query).unwrap();
    assert_eq!(a, b);
}
