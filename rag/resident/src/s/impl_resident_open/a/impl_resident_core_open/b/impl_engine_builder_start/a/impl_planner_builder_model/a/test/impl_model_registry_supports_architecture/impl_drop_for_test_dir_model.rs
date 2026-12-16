use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl Drop for TestDirModel {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
