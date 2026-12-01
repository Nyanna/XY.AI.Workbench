use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl TableSink for AccessSink {
    fn write_visible(&self, region: &RegionHandle, bytes: &[u8]) -> Result<(), String> {
        let target = (self.resolve)(region)
            .ok_or_else(|| {
                format!("region at offset {} cannot be resolved", region.offset())
            })?;
        target.write(0, bytes).map_err(|e| e.to_string())?;
        if let Some(event) = (self.after_write)()? {
            event.wait().map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
