use crate::a::failed_sink::FailedSink;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;

impl TableSink for FailedSink {
    fn write_visible(
        &self,
        _region: &RegionHandle,
        _bytes: &[u8],
    ) -> Result<(), String> {
        Err(self.0.clone())
    }
}
