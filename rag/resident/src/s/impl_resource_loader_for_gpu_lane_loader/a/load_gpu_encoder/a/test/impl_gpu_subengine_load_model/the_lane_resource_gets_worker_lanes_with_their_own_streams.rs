use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::job_subengine::JobSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_subengine::MetaSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::noop_runner::NoopRunner;
use crate::a::priority::Priority;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::lane_cfg::lane_cfg;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::subengine_with::subengine_with;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::ops::Deref;
use std::sync::Arc;

#[test]
fn the_lane_resource_gets_worker_lanes_with_their_own_streams() {
    let backend = MockBackendFixture::single();
    let mut cfg = configFixture();
    cfg.worker_lanes = 3;
    let sub = subengine_with(&backend, cfg);
    let resource = sub
        .build_lane_resource(
            lane_cfg(Gpu(0), true, Tasks(4)),
            Arc::new(NoopRunner),
        )
        .unwrap();
    assert_eq!(resource.lane_count(), 3);
    assert_eq!(resource.idle_lanes(), 3);
    assert_eq!(* lock(& backend.streams), vec![(0, Priority::High); 3]);
    assert!(! sub.core().is_active());
    sub.activate().unwrap();
    assert_eq!(lock(& backend.streams).len(), 3 + 5);
}
