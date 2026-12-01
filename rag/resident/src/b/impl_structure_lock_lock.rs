use crate::a::structure_guard::StructureGuard;
use crate::a::structure_lock::StructureLock;
use crate::a::lock::lock;

impl StructureLock {
    /// Recovers a poisoned lock.
    pub(crate) fn lock(&self) -> StructureGuard<'_> {
        StructureGuard { _guard: lock(&self.inner) }
    }
}
