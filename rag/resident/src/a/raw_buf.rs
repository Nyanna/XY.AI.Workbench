use std::ptr::NonNull;

/// Zeroed, granule-aligned heap block. Never exposes its address outside this module.
pub(crate) struct RawBuf {
    pub(crate) ptr: NonNull<u8>,
    pub(crate) len: usize,
}
