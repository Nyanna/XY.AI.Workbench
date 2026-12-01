use crate::c::loaded_tokenizer::LoadedTokenizer;
#[cfg(test)]
use crate::f::encode_and_batch::b::encode_texts::b::impl_encoding_schema_encode::impl_encoding_schema_encode::tests::loaded_with::loaded_with;

pub(crate) fn loadedEncoding(max_seq_len: usize) -> LoadedTokenizer {
    loaded_with(max_seq_len, true, "query: ")
}
