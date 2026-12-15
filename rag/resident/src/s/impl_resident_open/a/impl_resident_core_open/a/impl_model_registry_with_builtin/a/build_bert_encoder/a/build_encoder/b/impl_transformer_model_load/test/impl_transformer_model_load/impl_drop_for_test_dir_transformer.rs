use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::impl_transformer_model_load::tests::test_dir_transformer::TestDirTransformer;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TestDirTransformer {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
