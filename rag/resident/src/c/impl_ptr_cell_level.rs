use crate::a::level_level::LevelLevel;
use crate::b::ptr_cell::PtrCell;

impl PtrCell {
    pub(crate) fn level(&self) -> LevelLevel {
        self.level
    }
}
