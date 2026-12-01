use crate::a::arena_kind::ArenaKind;

impl ArenaKind {
    /// True for Weights, IndexSegments, Workspace and ParameterBlock.
    pub(crate) fn is_device(self) -> bool {
        matches!(
            self,
            ArenaKind::Weights
                | ArenaKind::IndexSegments
                | ArenaKind::Workspace
                | ArenaKind::ParameterBlock
        )
    }
}

#[cfg(test)]
#[path = "test/impl_arena_kind_is_device.rs"]
mod tests;
