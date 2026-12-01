use crate::a::chunk_sizer::ChunkSizer;
use std::option::Option;

impl ChunkSizer {
    pub(crate) fn throughput(&self) -> Option<f64> {
        self.throughput
    }
}
