use crate::g::index_store::IndexStore;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::result::Result::Err;

#[test]
fn invalid_names_are_rejectedInvalidNames() {
    let dir = scratch_dirScratchDir("store-invalid-name");
    for name in ["", ".", "..", "a/b", "a\\b"] {
        assert!(
            matches!(IndexStore::open(&dir, name, &e5_descriptor()), Err(ResidentError::Config(_))),
            "{name:?}"
        );
    }
    assert!(!dir.exists());
}
