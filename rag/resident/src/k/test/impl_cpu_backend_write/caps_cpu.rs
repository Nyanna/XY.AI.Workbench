use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use std::default::Default;

pub(crate) fn capsCpu() -> ArenaCapacities {
    let mut c = ArenaCapacities::default();
    c.set(ArenaKind::Weights, 64 * KIB);
    c.set(ArenaKind::IndexSegments, 64 * KIB);
    c.set(ArenaKind::Workspace, 16 * KIB);
    c.set(ArenaKind::ParameterBlock, 4 * KIB);
    c.set(ArenaKind::MappedHost, 16 * KIB);
    c
}
