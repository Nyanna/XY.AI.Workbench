use crate::a::arena_kind::ArenaKind;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::all_vram::allVram;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::small_file::small_file;
use std::ops::DerefMut;
use std::option::Option::Some;

#[test]
fn a_copy_error_frees_the_extent_again() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    *lock(&backend.shrink) = Some(ArenaKind::Weights);
    let vram = managerVram(&backend);
    let err = vram.stage_weights(&file, &allVram).err().unwrap();
    assert!(
        matches!(err, GpuError::Weights(WeightError::CapacityExceeded { .. })), "{err:?}"
    );
    assert_eq!(vram.weights_used(), 0);
}
