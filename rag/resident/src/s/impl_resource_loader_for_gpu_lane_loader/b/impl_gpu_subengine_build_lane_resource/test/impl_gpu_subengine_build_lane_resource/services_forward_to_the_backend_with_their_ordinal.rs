use crate::a::addr::Addr;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::k::gpu_services::GpuServices;
use crate::k::index_services::IndexServices;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_beyond::MIB_BEYOND;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::segments_base::SEGMENTS_BASE;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index_fn::rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::segment_handle::segment_handle;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::services::services;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn services_forward_to_the_backend_with_their_ordinal() {
    let rig = rigIndex();
    let handle = segment_handle(&rig);
    let s0 = services(&rig, 0, "a");
    let s3 = services(&rig, 3, "b");
    assert_eq!(s0.device_base(&handle), Some(Addr(SEGMENTS_BASE + handle.offset())));
    assert_eq!(
        s3.device_base(&handle),
        Some(Addr(SEGMENTS_BASE + 3 * 0x1_0000_0000 + handle.offset()))
    );
    let event = s0.write_visible(&handle, 8, &[1, 2, 3, 4]).unwrap();
    assert!(event.is_complete().unwrap());
    assert_eq!(rig.backend.read_segments(0, handle.offset() + 8, 4), vec![1, 2, 3, 4]);
    assert_eq!(rig.backend.visible_writes.load(Ordering::SeqCst), 1);
    assert!(s0.write_visible(&handle, MIB_BEYOND, &[1]).is_err());
}
