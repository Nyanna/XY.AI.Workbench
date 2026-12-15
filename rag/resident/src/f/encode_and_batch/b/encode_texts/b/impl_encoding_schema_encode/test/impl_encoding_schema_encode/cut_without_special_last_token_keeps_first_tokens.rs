use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_with::loaded_with;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mv_::mv;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;

#[test]
fn cut_without_special_last_token_keeps_first_tokens() {
    let t = loaded_with(32, false, "query: ");
    let d = mv(6, 2).encode(&t, "hello world", Passage).unwrap();
    assert_eq!(d.ids, vec![8, 2]);
    let q = mv(3, 2).encode(&t, "hello world", Query).unwrap();
    assert_eq!(q.ids, vec![7, 2, 3]);
}
