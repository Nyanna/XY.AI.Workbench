#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::cls::CLS;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mask_encoding::MASKEncoding;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::sep::SEP;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::assert_mask::assert_mask;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_encoding::loadedEncoding;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mv_::mv;

#[test]
fn query_is_padded_with_mask_token_to_fixed_length() {
    let t = loadedEncoding(32);
    let q = mv(6, 8).encode(&t, "hello", EmbedMode::Query).unwrap();
    assert_eq!(q.ids, vec![CLS, 7, 2, SEP, MASKEncoding, MASKEncoding]);
    assert_mask(&q);
}
