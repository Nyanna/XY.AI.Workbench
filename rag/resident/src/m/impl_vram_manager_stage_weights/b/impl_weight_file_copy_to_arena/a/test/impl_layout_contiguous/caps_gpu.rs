use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_mib_gpu::TEST_MIBGpu;
use std::default::Default;

pub(crate) fn capsGpu() -> ArenaCapacities {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::Weights, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::IndexSegments, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::Workspace, 8 * TEST_MIBGpu);
    caps.set(ArenaKind::Staging, 4 * TEST_MIBGpu);
    caps.set(ArenaKind::ParameterBlock, TEST_MIBGpu);
    caps.set(ArenaKind::MappedHost, 2 * TEST_MIBGpu);
    caps
}
