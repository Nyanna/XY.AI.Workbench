use crate::a::level::Level;
use crate::b::ptr_cell::PtrCell;
use std::clone::Clone;
use std::sync::Arc;

impl PtrCell {
    #[cfg(test)]
    pub(crate) fn share(&self) -> PtrCell {
        PtrCell {
            ptr: self.ptr,
            _keepalive: Arc::clone(&self._keepalive),
            level: self.level,
        }
    }
}
