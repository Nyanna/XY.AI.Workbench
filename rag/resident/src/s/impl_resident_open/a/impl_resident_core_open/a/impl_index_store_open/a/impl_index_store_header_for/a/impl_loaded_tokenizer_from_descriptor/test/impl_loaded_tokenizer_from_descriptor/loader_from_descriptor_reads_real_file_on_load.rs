use crate::a::d_type_d::DTypeD;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;

#[test]
fn loader_from_descriptor_reads_real_file_on_load() {
    let d = ModelDescriptor::e5_small_default(&model_dirTokenizerLoader(), DTypeD::F32);
    let t = TokenizerLoader::from_descriptor(&d).load().unwrap();
    assert_eq!(t.pad_token_id(), 1);
    assert_eq!(t.max_seq_len(), 512);
}
