use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::model_dir_tokenizer::model_dirTokenizer;

#[test]
fn descriptor_zero_seq_len_is_invalid() {
    let mut d = ModelDescriptor::e5_small_default(&model_dirTokenizer(), DTypeD::F32);
    d.max_seq_len = 0;
    let err = TokenizerTokenizer::from_descriptor(&d).err().unwrap();
    assert!(matches!(err, TokenizerError::InvalidConfig { .. }));
}
