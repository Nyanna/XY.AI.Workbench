use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::ids_tokenizer::idsTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::option::Option::Some;

#[test]
fn real_model_is_ready() {
    let path = model_dirTokenizerLoader().join(TOKENIZER_FILE_NAME);
    let t = LoadedTokenizer::from_file(&path, schema(), 8).unwrap();
    assert_eq!(t.id(), path.to_string_lossy());
    assert_eq!(t.pad_token(), "<pad>");
    assert_eq!(t.pad_token_id(), 1);
    assert_eq!(t.tokenizer().token_to_id(t.pad_token()), Some(t.pad_token_id()));
    assert!(t.tokenizer().get_padding().is_none());
    assert_eq!(t.max_seq_len(), 8);
    let encoded = idsTokenizer(&t, &"word ".repeat(100));
    assert_eq!(encoded.len(), 8);
    assert_eq!(* encoded.last().unwrap(), 2);
}
