use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use std::default::Default;

pub(crate) fn capsCpu() -> ArenaCapacities {
    let mut c = ArenaCapacities::default();
    c.set(Weights, 64 * KIB);
    c.set(IndexSegments, 64 * KIB);
    c.set(Workspace, 16 * KIB);
    c.set(ParameterBlock, 4 * KIB);
    c.set(MappedHost, 16 * KIB);
    c
}
