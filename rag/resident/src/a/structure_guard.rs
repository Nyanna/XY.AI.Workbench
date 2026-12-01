use std::sync::MutexGuard;

pub(crate) struct StructureGuard<'a> {
    pub(crate) _guard: MutexGuard<'a, ()>,
}
