use crate::a::chunk_sizer::ChunkSizer;
use crate::f::score_range::c::run_chunks::a::impl_chunk_sizer_observe::a::ema_alpha::EMA_ALPHA;
use std::cmp::Ord;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

impl ChunkSizer {
    pub(crate) fn observe(&mut self, slots: u32, elapsed: Duration) {
        if slots == 0 {
            return;
        }
        let secs = elapsed.max(MIN_ELAPSED).as_secs_f64();
        let sample = slots as f64 / secs;
        self.throughput = Some(match self.throughput {
            None => sample,
            Some(t) => EMA_ALPHA * sample + (1.0 - EMA_ALPHA) * t,
        });
    }
}

pub(crate) const MIN_ELAPSED: Duration = Duration::from_micros(1);

#[cfg(test)]
#[path = "test/impl_chunk_sizer_observe.rs"]
mod tests;
