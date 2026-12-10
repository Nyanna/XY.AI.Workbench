use crate::p::gpu_subengine::GpuSubengine;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;

#[test]
fn lane_work_before_activation_fails_with_not_active() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    let err = sub.core().with_lane(LaneKind::Query, |_| ()).unwrap_err();
    assert_eq!(err, SubengineError::NotActive);
}
