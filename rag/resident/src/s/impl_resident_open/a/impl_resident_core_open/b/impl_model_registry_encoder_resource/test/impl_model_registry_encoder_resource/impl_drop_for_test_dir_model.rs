use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::test_dir_model::TestDirModel;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl Drop for TestDirModel {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
