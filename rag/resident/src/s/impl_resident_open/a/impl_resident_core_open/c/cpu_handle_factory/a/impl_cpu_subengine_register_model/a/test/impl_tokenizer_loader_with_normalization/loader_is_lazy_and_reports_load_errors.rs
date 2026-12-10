use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_loader::ResourceLoader;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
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
