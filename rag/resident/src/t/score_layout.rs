/// Byte layout of the device buffers of one scoring launch inside one workspace region: slot
/// ring, query, scores and the completion counters. Offsets are relative to the region start and
/// aligned in device memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScoreLayout {
    pub(crate) slots: usize,
    pub(crate) query: usize,
    pub(crate) scores: usize,
    /// 4 bytes block counter, 4 bytes padding, 8 bytes completion counter.
    pub(crate) counters: usize,
    pub(crate) len: usize,
}
const ALIGN: usize = 16;
impl ScoreLayout {
    /// Layout for `slots` ring slots and a query of `dim` values in a region that starts at
    /// device address `origin`.
    pub(crate) fn new(slots: usize, dim: usize, origin: u64) -> ScoreLayout {
        let align = |value: usize| value.div_ceil(ALIGN) * ALIGN;
        let pad = (origin as usize).wrapping_neg() % ALIGN;
        let ring = pad;
        let query = ring + align(slots * 4);
        let scores = query + align(dim * 4);
        let counters = scores + align(slots * 4);
        ScoreLayout {
            slots: ring,
            query,
            scores,
            counters,
            len: counters + ALIGN,
        }
    }
}
#[cfg(test)]
#[path = "test/score_layout.rs"]
mod tests;
