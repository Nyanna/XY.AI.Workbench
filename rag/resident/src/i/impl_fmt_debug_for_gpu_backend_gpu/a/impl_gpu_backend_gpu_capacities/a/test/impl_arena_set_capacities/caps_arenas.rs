use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use std::default::Default;

pub(crate) fn capsArenas(w: u64, i: u64, ws: u64, st: u64, pb: u64, mh: u64) -> ArenaCapacities {
    let mut c = ArenaCapacities::default();
    c.set(ArenaKind::Weights, w);
    c.set(ArenaKind::IndexSegments, i);
    c.set(ArenaKind::Workspace, ws);
    c.set(ArenaKind::Staging, st);
    c.set(ArenaKind::ParameterBlock, pb);
    c.set(ArenaKind::MappedHost, mh);
    c
}
