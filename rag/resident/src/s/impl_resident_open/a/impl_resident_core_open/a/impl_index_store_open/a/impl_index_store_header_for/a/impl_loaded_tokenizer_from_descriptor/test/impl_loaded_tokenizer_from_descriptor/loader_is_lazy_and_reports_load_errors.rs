use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_loader::ResourceLoader;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::clone::Clone;

#[test]
fn loader_is_lazy_and_reports_load_errors() {
    let path = model_dirTokenizerLoader().join("missing").join(TOKENIZER_FILE_NAME);
    let loader = TokenizerLoader::from_file(path.clone(), schema(), 8);
    let msg = loader.load().unwrap_err();
    assert!(
        msg.starts_with(& format!("Tokenizer konnte nicht geladen werden ({})", path
        .display()))
    );
}
