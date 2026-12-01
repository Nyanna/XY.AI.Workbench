#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::cls::CLS;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::sep::SEP;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::assert_mask::assert_mask;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_encoding::loadedEncoding;

#[test]
fn prefix_schema_uses_general_truncation_only() {
    let t = loadedEncoding(4);
    let q = EncodingSchema::Prefix
        .encode(&t, "hello world hello world", EmbedMode::Query)
        .unwrap();
    assert_eq!(q.ids, vec![CLS, 4, 6, SEP]);
    assert_mask(&q);
}
