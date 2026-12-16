use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::all_vram::allVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::manager_vram::managerVram;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::small_file::small_file;
use std::mem::drop;
use std::sync::atomic::Ordering;

#[test]
fn a_set_keeps_the_arena_reserved_while_it_lives() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let set = vram.stage_weights(&file, &allVram).unwrap();
    drop(vram);
    assert!(backend.live.load(Ordering::SeqCst) > 0);
    drop(set);
    assert_eq!(backend.live.load(Ordering::SeqCst), 0);
}
