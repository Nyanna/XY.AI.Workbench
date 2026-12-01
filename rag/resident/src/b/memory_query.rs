use crate::a::mem_info::MemInfo;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Replaceable memory query, implemented by a device adapter or a test mock.
pub(crate) trait MemoryQuery: Send + Sync {
    fn query(&self) -> Result<MemInfo, String>;
}
