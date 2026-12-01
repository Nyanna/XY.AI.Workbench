use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::all_vram::allVram;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::offsets::offsets;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::small_file::small_file;
use std::clone::Clone;
use std::mem::drop;
use std::ops::Index;
use std::sync::Arc;

#[test]
fn dropping_the_last_arc_frees_the_extent_for_reuse() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let first = vram.stage_weights(&file, &allVram).unwrap();
    let keep = Arc::clone(&first);
    drop(first);
    assert_eq!(vram.weights_used(), 1024);
    drop(keep);
    assert_eq!(vram.weights_used(), 0);
    let again = vram.stage_weights(&file, &allVram).unwrap();
    assert_eq!(offsets(& again) [0].1, 0);
    assert_eq!(vram.weights_used(), 1024);
}
