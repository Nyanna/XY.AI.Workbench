use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TestDirEncoderBuild {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
