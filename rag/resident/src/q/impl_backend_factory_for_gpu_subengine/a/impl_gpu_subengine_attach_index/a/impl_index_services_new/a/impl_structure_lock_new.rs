use crate::a::structure_lock::StructureLock;
use std::sync::Mutex;

impl StructureLock {
    pub(crate) fn new() -> StructureLock {
        StructureLock { inner: Mutex::new(()) }
    }
}
