use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counter_model::COUNTERModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;
use std::sync::atomic::Ordering;

impl TestDirModel {
    pub(crate) fn new() -> TestDirModel {
        let n = COUNTERModel.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir()
            .join(format!("model_registry_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        TestDirModel(path)
    }
}
