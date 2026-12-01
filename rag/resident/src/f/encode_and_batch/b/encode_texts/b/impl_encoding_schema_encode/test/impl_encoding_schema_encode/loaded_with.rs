use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::tokenizer_encoding::tokenizerEncoding;
use std::string::ToString;

pub(crate) fn loaded_with(
    max_seq_len: usize,
    with_specials: bool,
    query_prefix: &str,
) -> LoadedTokenizer {
    let schema = TokenizerSchema {
        query_prefix: query_prefix.to_string(),
        passage_prefix: "passage: ".to_string(),
    };
    LoadedTokenizer::from_tokenizer(
        tokenizerEncoding(with_specials),
        "test",
        schema,
        max_seq_len,
        )
        .unwrap()
}
