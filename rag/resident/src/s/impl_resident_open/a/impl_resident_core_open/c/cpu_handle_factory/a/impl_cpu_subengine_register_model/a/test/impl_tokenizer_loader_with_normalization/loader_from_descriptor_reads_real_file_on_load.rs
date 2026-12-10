use crate::a::d_type::DType;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::model_dir_tokenizer_loader::model_dirTokenizerLoader;

#[test]
fn loader_from_descriptor_reads_real_file_on_load() {
    let d = ModelDescriptor::e5_small_default(&model_dirTokenizerLoader(), DType::F32);
    let t = TokenizerLoader::from_descriptor(&d).load().unwrap();
    assert_eq!(t.pad_token_id(), 1);
    assert_eq!(t.max_seq_len(), 512);
}
