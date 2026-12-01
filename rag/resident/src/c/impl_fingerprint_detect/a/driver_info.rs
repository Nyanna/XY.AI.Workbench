use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::string::String;

/// Supplied by the GPU binding; `None` means unknown.
pub(crate) trait DriverInfo: Send + Sync {
    fn gpu_name(&self) -> Option<String>;
    fn compute_capability(&self) -> Option<(u32, u32)>;
    fn driver_version(&self) -> Option<String>;
}
