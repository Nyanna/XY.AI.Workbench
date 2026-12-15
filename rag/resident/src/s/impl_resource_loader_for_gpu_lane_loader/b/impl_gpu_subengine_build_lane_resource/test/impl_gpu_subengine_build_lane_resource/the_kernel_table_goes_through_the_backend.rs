use crate::a::device_handle::DeviceHandle;
use crate::k::gpu_services::GpuServices;
use crate::k::index_services::IndexServices;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index_fn::rigIndex;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::services::services;
use std::ops::Deref;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn the_kernel_table_goes_through_the_backend() {
    let rig = rigIndex();
    let s = services(&rig, 0, "a");
    let mut lane = Lane::new(LaneConfig::preset(Query, GpuHandle(0)), None);
    let first = s.write_kernel_table(&mut lane, &[9, 9]).unwrap();
    let second = s.write_kernel_table(&mut lane, &[7]).unwrap();
    assert_ne!(first, second);
    assert_eq!(*lock(&rig.backend.tables), vec![vec![9, 9], vec![7]]);
}
