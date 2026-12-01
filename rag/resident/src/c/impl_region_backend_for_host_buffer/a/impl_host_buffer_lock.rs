use crate::a::host_buffer::HostBuffer;
use std::sync::MutexGuard;
use std::vec::Vec;

impl HostBuffer {
    pub(crate) fn lock(&self) -> MutexGuard<'_, Vec<u8>> {
        self.bytes.lock().unwrap_or_else(|p| p.into_inner())
    }
}
