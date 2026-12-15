use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::model_dir_tokenizer::model_dirTokenizer;

pub(crate) fn loadTokenizer(max_len: usize) -> TokenizerTokenizer {
    TokenizerTokenizer::from_file(&model_dirTokenizer().join(TOKENIZER_FILE_NAME), max_len).unwrap()
}
