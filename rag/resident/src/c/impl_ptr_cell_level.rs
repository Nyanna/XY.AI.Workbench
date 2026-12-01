use crate::a::level::Level;
use crate::b::ptr_cell::PtrCell;

impl PtrCell {
    pub(crate) fn level(&self) -> Level {
        self.level
    }
}
