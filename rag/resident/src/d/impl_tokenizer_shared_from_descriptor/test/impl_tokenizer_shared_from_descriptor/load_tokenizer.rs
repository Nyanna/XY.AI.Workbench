use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer::Tokenizer;
use crate::a::tokenizer_error::TokenizerError;
#[cfg(test)]
use crate::d::impl_tokenizer_shared_from_descriptor::impl_tokenizer_shared_from_descriptor::tests::model_dir_tokenizer::model_dirTokenizer;

pub(crate) fn loadTokenizer(max_len: usize) -> Tokenizer {
    Tokenizer::from_file(&model_dirTokenizer().join(TOKENIZER_FILE_NAME), max_len).unwrap()
}
