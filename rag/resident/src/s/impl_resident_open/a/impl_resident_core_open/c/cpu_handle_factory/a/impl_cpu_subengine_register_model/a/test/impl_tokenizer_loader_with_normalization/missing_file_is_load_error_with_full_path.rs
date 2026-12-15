use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
use std::result::Result::Err;
use crate::a::tokenizer_load_error::TokenizerLoadError::Load;

#[test]
fn missing_file_is_load_error_with_full_path() {
    let path = model_dirTokenizerLoader().join("does-not-exist").join(TOKENIZER_FILE_NAME);
    match LoadedTokenizer::from_file(&path, schema(), 8) {
        Err(Load { path: p, cause }) => {
            assert_eq!(p, path);
            assert!(! cause.is_empty());
        }
        other => panic!("unexpected: {other:?}"),
    }
}
