use crate::a::doorbell_cell::DoorbellCell;
use std::clone::Clone;
use std::sync::Arc;

impl DoorbellCell {
    #[cfg(test)]
    pub(crate) fn share(&self) -> DoorbellCell {
        DoorbellCell {
            ptr: self.ptr,
            _keepalive: Arc::clone(&self._keepalive),
        }
    }
}
