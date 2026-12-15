use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::test_mib_gpu::TEST_MIBGpu;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;

pub(crate) fn capsGpu() -> ArenaCapacities {
    let mut caps = ArenaCapacities::default();
    caps.set(Weights, 8 * TEST_MIBGpu);
    caps.set(IndexSegments, 8 * TEST_MIBGpu);
    caps.set(Workspace, 8 * TEST_MIBGpu);
    caps.set(Staging, 4 * TEST_MIBGpu);
    caps.set(ParameterBlock, TEST_MIBGpu);
    caps.set(MappedHost, 2 * TEST_MIBGpu);
    caps
}
