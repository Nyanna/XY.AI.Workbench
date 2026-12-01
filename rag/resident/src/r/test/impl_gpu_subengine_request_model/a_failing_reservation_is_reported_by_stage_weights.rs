use crate::a::arena_kind::ArenaKind;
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
use crate::a::lock::lock;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::small_file::small_file;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn a_failing_reservation_is_reported_by_stage_weights() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    *lock(&backend.fail_reserve) = Some(ArenaKind::Weights);
    let vram = managerVram(&backend);
    assert!(matches!(vram.stage_weights(& file, & allVram), Err(GpuError::Backend(_))));
    assert_eq!(vram.weights_used(), 0);
}
