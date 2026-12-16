use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_gpu_config::resident_gpu_config;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn index_and_workspace_arenas_take_the_given_capacities() {
    let gpu = resident_gpu_config(3 << 20, 5 << 20);
    assert_eq!(gpu.arenas.get(ArenaKind::IndexSegments), 3 << 20);
    assert_eq!(gpu.arenas.get(ArenaKind::Workspace), 5 << 20);
    for kind in [Weights, Staging, ParameterBlock, MappedHost] {
        assert!(gpu.arenas.get(kind) > 0, "{kind:?} has no capacity");
    }
    assert!(gpu.validate().is_ok());
}
