use crate::c::access_region::AccessRegion;

/// Device readback over the IndexSegments arena of a GPU: addresses are translated into arena
/// offsets and read synchronously.
pub(crate) struct ArenaReadback {
    pub(crate) region: AccessRegion,
    /// Device address of byte 0 of the arena.
    pub(crate) base: u64,
}
