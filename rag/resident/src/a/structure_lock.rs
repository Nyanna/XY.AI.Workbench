use std::default::Default;
use std::sync::Mutex;

/// The one structure lock of the sub-engine. Not reentrant.
#[derive(Debug, Default)]
pub(crate) struct StructureLock {
    pub(crate) inner: Mutex<()>,
}
