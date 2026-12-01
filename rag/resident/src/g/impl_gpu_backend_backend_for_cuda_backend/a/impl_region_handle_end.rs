use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    /// Exclusive end: `offset + len` (never overflows, see `new`).
    pub(crate) fn end(&self) -> u64 {
        self.offset + self.len
    }
}

#[cfg(test)]
#[path = "test/impl_region_handle_end.rs"]
mod tests;
