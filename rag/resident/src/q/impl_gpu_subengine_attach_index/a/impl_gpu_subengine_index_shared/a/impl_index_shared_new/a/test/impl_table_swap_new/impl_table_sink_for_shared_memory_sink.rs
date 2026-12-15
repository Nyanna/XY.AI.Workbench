use crate::b::region_handle::RegionHandle;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::shared_memory_sink::SharedMemorySink;
use crate::c::table_sink::TableSink;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::fence;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;

impl TableSink for SharedMemorySink {
    fn write_visible(
            &self,
            region: &RegionHandle,
            bytes: &[u8],
        ) -> Result<(), String> {
            let base = (region.offset() / 8) as usize;
            for (i, chunk) in bytes.chunks(8).enumerate() {
                let mut word = [0u8; 8];
                word[..chunk.len()].copy_from_slice(chunk);
                self.words[base + i].store(u64::from_le_bytes(word), Relaxed);
            }
            fence(Release);
            Ok(())
        }
}
