use crate::a::chunk_sizer::ChunkSizer;
use std::cmp::Ord;
use std::option::Option::None;
use std::option::Option::Some;

impl ChunkSizer {
    pub(crate) fn next_len(&self) -> u32 {
        match self.throughput {
            None => self.min_len,
            Some(t) => {
                let raw = (t * self.target.as_secs_f64()).round();
                let clamped = raw.clamp(self.min_len as f64, self.max_len as f64);
                (clamped as u32).clamp(self.min_len, self.max_len)
            }
        }
    }
}

#[cfg(test)]
#[path = "test/impl_chunk_sizer_next_len.rs"]
mod tests;
