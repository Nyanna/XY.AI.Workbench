use crate::a::d_type_d::DTypeD;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
use std::string::String;

#[test]
fn from_descriptor_uses_config_directory_and_descriptor_values() {
    let mut d = ModelDescriptor::e5_small_default(&model_dirTokenizerLoader(), DTypeD::F32);
    d.passage_prefix = String::new();
    let t = LoadedTokenizer::from_descriptor(&d).unwrap();
    assert_eq!(t.id(), model_dirTokenizerLoader().join(TOKENIZER_FILE_NAME).to_string_lossy());
    assert_eq!(t.max_seq_len(), 512);
    assert_eq!(t.schema().query_prefix, "query: ");
    assert_eq!(t.schema().passage_prefix, "");
}
