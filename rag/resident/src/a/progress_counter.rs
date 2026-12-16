use std::fmt;
use std::marker::Send;
use std::marker::Sync;

/// Read access to the progress counter in mapped host memory.
pub(crate) trait ProgressCounter: Send + Sync + fmt::Debug {
    /// Completed queries; non-blocking.
    fn load(&self) -> u64;
}
