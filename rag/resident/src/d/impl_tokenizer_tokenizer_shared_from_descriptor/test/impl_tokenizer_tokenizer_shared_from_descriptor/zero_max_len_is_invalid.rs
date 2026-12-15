use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::model_dir_tokenizer::model_dirTokenizer;

#[test]
fn zero_max_len_is_invalid() {
    let err = TokenizerTokenizer::from_file(&model_dirTokenizer().join(TOKENIZER_FILE_NAME), 0)
        .err()
        .unwrap();
    assert!(matches!(err, TokenizerError::InvalidConfig { .. }));
}
