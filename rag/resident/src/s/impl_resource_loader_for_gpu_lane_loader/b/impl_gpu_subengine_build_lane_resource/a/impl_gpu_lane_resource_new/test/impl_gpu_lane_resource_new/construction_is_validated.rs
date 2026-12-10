use crate::a::batch_limit::BatchLimit;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::lane_set_error::LaneSetError;
use crate::e::resource_exec::ResourceExec;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::cpu_lane_lane::cpu_laneLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::tokens::tokens;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::try_new::try_new;
use std::ops::Fn;
use std::option::Option::Some;

#[test]
fn construction_is_validated() {
    let lane = || vec![cpu_laneLane(LaneKind::Query)];
    assert_eq!(try_new(BatchLimit::Tasks(1), vec![]).err(), Some(LaneSetError::NoLanes));
    assert_eq!(try_new(tokens(0, 8), lane()).err(), Some(LaneSetError::InvalidLimit));
    assert_eq!(try_new(tokens(8, 0), lane()).err(), Some(LaneSetError::InvalidLimit));
    assert_eq!(
        try_new(BatchLimit::Tasks(0), lane()).err(), Some(LaneSetError::InvalidLimit)
    );
    let res = try_new(
        tokens(8, 8),
        vec![cpu_laneLane(LaneKind::Query), cpu_laneLane(LaneKind::Insert)],
        )
        .unwrap();
    assert_eq!(res.lane_count(), 2);
    assert_eq!(res.idle_lanes(), 2);
    assert!(res.has_capacity());
}
