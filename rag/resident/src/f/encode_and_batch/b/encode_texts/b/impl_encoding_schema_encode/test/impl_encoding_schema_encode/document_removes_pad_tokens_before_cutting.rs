use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::cls::CLS;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::sep::SEP;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::assert_mask::assert_mask;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_encoding::loadedEncoding;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mv_::mv;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;

#[test]
fn document_removes_pad_tokens_before_cutting() {
    let t = loadedEncoding(32);
    let d = mv(6, 4)
        .encode(&t, "hello [PAD] world [PAD] hello", Passage)
        .unwrap();
    assert_eq!(d.ids, vec![CLS, 8, 2, SEP]);
    let short = mv(6, 8).encode(&t, "[PAD] hello [PAD]", Passage).unwrap();
    assert_eq!(short.ids, vec![CLS, 8, 2, SEP]);
    assert_mask(&short);
}
