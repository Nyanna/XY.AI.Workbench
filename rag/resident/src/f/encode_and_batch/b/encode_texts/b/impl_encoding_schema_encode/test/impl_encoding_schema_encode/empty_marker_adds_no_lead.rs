use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::cls::CLS;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::mask_encoding::MASKEncoding;
use crate::a::multi_vector_schema::MultiVectorSchema;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::sep::SEP;
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_encoding::loadedEncoding;
use std::string::String;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;

#[test]
fn empty_marker_adds_no_lead() {
    let t = loadedEncoding(32);
    let schema = MultiVector(MultiVectorSchema {
        query_marker: String::new(),
        document_marker: String::new(),
        max_query_len: 4,
        max_document_len: 4,
        mask_token_id: MASKEncoding,
    });
    let q = schema.encode(&t, "hello", Query).unwrap();
    assert_eq!(q.ids, vec![CLS, 2, SEP, MASKEncoding]);
    let d = schema.encode(&t, "", Passage).unwrap();
    assert_eq!(d.ids, vec![CLS, SEP]);
}
