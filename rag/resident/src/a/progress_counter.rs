use std::fmt;
use std::marker::Send;
use std::marker::Sync;
use std::fmt::Debug;

/// Read access to the progress counter in mapped host memory.
pub(crate) trait ProgressCounter: Send + Sync + Debug {
    /// Completed queries; non-blocking.
    fn load(&self) -> u64;
}
