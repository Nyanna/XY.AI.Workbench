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
use std::cmp::PartialEq;
use std::ops::Index;
use std::string::ToString;

#[test]
fn later_sets_follow_the_earlier_ones_and_stay_aligned() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let first = vram.stage_weights(&file, &allVram).unwrap();
    let second = vram.stage_weights(&file, &|n| n != "c").unwrap();
    assert_eq!(offsets(& first) [0].1, 0);
    assert_eq!(
        offsets(& second), vec![("a".to_string(), 1024), ("b".to_string(), 1536)]
    );
    assert_eq!(vram.weights_used(), 1024 + 768);
    assert!(vram.weights_used() <= vram.weights_capacity());
}
