use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::arena_count::ARENA_COUNT;
use crate::a::arena_kind::ArenaKind;

impl ArenaKind {
    pub(crate) const ALL: [ArenaKind; ARENA_COUNT] = [
        Weights,
        IndexSegments,
        Workspace,
        Staging,
        ParameterBlock,
        MappedHost,
    ];
}
