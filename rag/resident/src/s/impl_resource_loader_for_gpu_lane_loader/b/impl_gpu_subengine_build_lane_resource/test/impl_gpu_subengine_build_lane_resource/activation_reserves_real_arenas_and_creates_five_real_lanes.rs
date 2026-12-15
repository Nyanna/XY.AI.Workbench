use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::j::vram_manager::VramManager;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_subengine::real_subengine;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::lane_kind::LaneKind::CopyD2H;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn activation_reserves_real_arenas_and_creates_five_real_lanes() {
    let (backend, sub) = real_subengine();
    let probe = RegionHandle::new(IndexSegments, 0, 16, Generation::INITIAL)
        .unwrap();
    assert!(backend.device_base(0, & probe).is_none());
    sub.activate().unwrap();
    sub.activate().unwrap();
    assert!(sub.core().is_active());
    let caps = configFixture().arenas;
    for kind in ArenaKind::ALL {
        let region = sub.vram().arena_region(kind).unwrap();
        assert_eq!(region.len() as u64, caps.get(kind), "{kind:?}");
    }
    assert_ne!(backend.device_base(0, & probe).unwrap().0, 0);
    for kind in [
        Query,
        Insert,
        Update,
        CopyH2D,
        CopyD2H,
    ] {
        let event = sub
            .core()
            .with_lane(kind, |lane| lane.record_event().unwrap())
            .unwrap();
        event.wait().unwrap();
        assert_eq!(event.device(), DeviceHandle::GpuHandle(0));
    }
}
