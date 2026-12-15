use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;

pub(crate) fn capsCpu() -> ArenaCapacities {
    let mut c = ArenaCapacities::default();
    c.set(Weights, 64 * KIB);
    c.set(IndexSegments, 64 * KIB);
    c.set(Workspace, 16 * KIB);
    c.set(ParameterBlock, 4 * KIB);
    c.set(MappedHost, 16 * KIB);
    c
}
