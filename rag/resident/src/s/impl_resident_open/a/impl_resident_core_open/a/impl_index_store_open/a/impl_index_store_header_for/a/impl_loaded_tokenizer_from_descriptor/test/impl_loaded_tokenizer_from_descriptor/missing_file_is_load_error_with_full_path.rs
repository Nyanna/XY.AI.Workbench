use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::result::Result::Err;

#[test]
fn missing_file_is_load_error_with_full_path() {
    let path = model_dirTokenizerLoader().join("does-not-exist").join(TOKENIZER_FILE_NAME);
    match LoadedTokenizer::from_file(&path, schema(), 8) {
        Err(TokenizerLoadError::Load { path: p, cause }) => {
            assert_eq!(p, path);
            assert!(! cause.is_empty());
        }
        other => panic!("unexpected: {other:?}"),
    }
}
