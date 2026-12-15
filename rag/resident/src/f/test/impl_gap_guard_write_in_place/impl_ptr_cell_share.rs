use crate::a::level_level::LevelLevel;
use crate::b::ptr_cell::PtrCell;
use std::clone::Clone;
use std::sync::Arc;

impl PtrCell {
    pub(crate) fn share(&self) -> PtrCell {
        PtrCell {
            ptr: self.ptr,
            _keepalive: Arc::clone(&self._keepalive),
            level: self.level,
        }
    }
}
