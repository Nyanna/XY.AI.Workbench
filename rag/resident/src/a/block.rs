/// One arena block; `host` is null for device blocks.
pub(crate) struct Block {
    pub(crate) dev: u64,
    pub(crate) host: *mut u8,
    pub(crate) len: u64,
}
