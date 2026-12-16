use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::score_layout::ScoreLayout;
use std::ops::Fn;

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

pub(crate) const ALIGN: usize = 16;

#[cfg(test)]
#[path = "test/impl_score_layout_new.rs"]
mod tests;
