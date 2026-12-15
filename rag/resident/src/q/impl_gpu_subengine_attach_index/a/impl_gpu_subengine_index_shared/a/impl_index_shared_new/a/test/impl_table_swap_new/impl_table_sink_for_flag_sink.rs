use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl TableSink for FlagSink {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        if self.fail.load(SeqCst) { Err("boom".to_string()) } else { Ok(()) }
    }
}
