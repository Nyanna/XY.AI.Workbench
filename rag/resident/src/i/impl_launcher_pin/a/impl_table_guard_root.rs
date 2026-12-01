use crate::h::table_guard::TableGuard;

impl TableGuard<'_> {
    /// Root value (arena offset) read at acquire time.
    pub(crate) fn root(&self) -> u64 {
        self.root
    }
}
