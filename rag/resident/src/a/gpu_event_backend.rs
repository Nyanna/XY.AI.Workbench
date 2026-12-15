use std::fmt;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::fmt::Debug;

/// Implemented by the GPU binding (opaque to this module).
pub(crate) trait GpuEventBackend: Send + Sync + Debug {
    fn query(&self) -> Result<bool, String>;
    fn synchronize(&self) -> Result<(), String>;
}
