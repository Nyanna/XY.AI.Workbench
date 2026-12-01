use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::small_file::small_file;
use std::cmp::PartialEq;

#[test]
fn the_extent_is_rounded_up_to_the_alignment() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let set = vram.stage_weights(&file, &|n| n != "c").unwrap();
    assert_eq!(set.bytes(), 768);
    assert_eq!(vram.weights_used(), 768);
}
