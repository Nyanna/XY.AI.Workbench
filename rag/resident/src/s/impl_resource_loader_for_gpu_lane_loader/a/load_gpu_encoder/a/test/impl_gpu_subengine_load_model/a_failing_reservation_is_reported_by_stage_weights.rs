use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::all_vram::allVram;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::manager_vram::managerVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::small_file::small_file;
use crate::a::arena_kind::ArenaKind::Weights;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn a_failing_reservation_is_reported_by_stage_weights() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    *lock(&backend.fail_reserve) = Some(Weights);
    let vram = managerVram(&backend);
    assert!(matches!(vram.stage_weights(& file, & allVram), Err(GpuError::Backend(_))));
    assert_eq!(vram.weights_used(), 0);
}
