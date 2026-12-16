use crate::a::arena_count::ARENA_COUNT;
use crate::a::arena_kind::ArenaKind;

impl ArenaKind {
    pub(crate) const ALL: [ArenaKind; ARENA_COUNT] = [
        ArenaKind::Weights,
        ArenaKind::IndexSegments,
        ArenaKind::Workspace,
        ArenaKind::Staging,
        ArenaKind::ParameterBlock,
        ArenaKind::MappedHost,
    ];
}
