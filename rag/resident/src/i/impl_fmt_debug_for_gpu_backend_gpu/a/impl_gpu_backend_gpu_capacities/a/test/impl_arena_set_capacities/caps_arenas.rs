use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;

pub(crate) fn capsArenas(w: u64, i: u64, ws: u64, st: u64, pb: u64, mh: u64) -> ArenaCapacities {
    let mut c = ArenaCapacities::default();
    c.set(Weights, w);
    c.set(IndexSegments, i);
    c.set(Workspace, ws);
    c.set(Staging, st);
    c.set(ParameterBlock, pb);
    c.set(MappedHost, mh);
    c
}
