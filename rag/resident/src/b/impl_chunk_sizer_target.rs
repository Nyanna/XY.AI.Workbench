use crate::a::chunk_sizer::ChunkSizer;
use std::time::Duration;

impl ChunkSizer {
    fn target(&self) -> Duration {
        self.target
    }
}
