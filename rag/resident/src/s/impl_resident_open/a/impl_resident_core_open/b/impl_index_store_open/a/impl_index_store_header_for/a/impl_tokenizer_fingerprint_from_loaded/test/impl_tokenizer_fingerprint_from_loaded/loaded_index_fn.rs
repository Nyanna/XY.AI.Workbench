use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::impl_tokenizer_fingerprint_from_loaded::tests::tokenizer_index::tokenizerIndex;
use std::string::ToString;

pub(crate) fn loadedIndex(extra: &str, max_seq_len: usize) -> LoadedTokenizer {
    let schema = TokenizerSchema {
        query_prefix: "query: ".to_string(),
        passage_prefix: "passage: ".to_string(),
    };
    LoadedTokenizer::from_tokenizer(tokenizerIndex(extra), "test", schema, max_seq_len)
        .unwrap()
}
