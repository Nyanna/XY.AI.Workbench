use crate::a::arena_kind::ArenaKind;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::subengine_fn::subengine;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::lane_kind::LaneKind::CopyD2H;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn activation_reserves_the_arenas_and_creates_five_lanes_with_streams() {
    let backend = MockBackendFixture::single();
    let sub = subengine(&backend);
    sub.activate().unwrap();
    assert!(sub.vram().arenas_ready());
    assert!(sub.core().is_active());
    assert_eq!(lock(& backend.reserved).len(), 6);
    let mut priorities: Vec<Priority> = lock(&backend.streams)
        .iter()
        .map(|(_, p)| *p)
        .collect();
    priorities.sort();
    assert_eq!(
        priorities, vec![Priority::Normal, Priority::Normal, Priority::Normal,
        Priority::Normal, Priority::High]
    );
    for kind in [
        Query,
        Insert,
        Update,
        CopyH2D,
        CopyD2H,
    ] {
        let has_stream = sub
            .core()
            .with_lane(kind, |lane| lane.stream().is_some())
            .unwrap();
        assert!(has_stream, "{kind:?}");
    }
}
