use crate::b::region_handle::RegionHandle;
use crate::c::write_result::WriteResult;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Implemented by the backend: write-pointer result of the range a step filled.
pub(crate) trait StepProgress: Send + Sync {
    fn write_result(&self, range: RegionHandle) -> Result<WriteResult, String>;
}
