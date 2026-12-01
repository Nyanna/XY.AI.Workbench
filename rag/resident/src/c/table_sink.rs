use crate::b::region_handle::RegionHandle;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

pub(crate) trait TableSink: Send + Sync {
    /// Writes `bytes` from the start of `region`. Returns only once the content is
    /// completely visible to the device (copy event completed or flush done).
    fn write_visible(&self, region: &RegionHandle, bytes: &[u8]) -> Result<(), String>;
}
