use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_vram::TestDirVram;
use crate::j::vram_manager::VramManager;
use crate::c::weight_file::WeightFile;
use crate::i::weight_set::WeightSet;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_vram::managerVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::offsets::offsets;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::small_file::small_file;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Index;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_sets_get_disjoint_extents() {
    let dir = TestDirVram::new();
    let file = small_file(&dir);
    let backend = MockBackendFixture::single();
    let vram = managerVram(&backend);
    let sets: Vec<Arc<WeightSet>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| vram.stage_weights(&file, &|n| n != "c").unwrap()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut starts: Vec<usize> = sets.iter().map(|s| offsets(s)[0].1).collect();
    starts.sort();
    for (i, start) in starts.iter().enumerate() {
        assert_eq!(* start, i * 768);
    }
    assert_eq!(vram.weights_used(), 8 * 768);
    assert!(vram.weights_used() <= vram.weights_capacity());
    drop(sets);
    assert_eq!(vram.weights_used(), 0);
}
