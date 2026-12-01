use crate::e::lane::Lane;

impl Lane {
    pub(crate) fn ensure_workspace(&mut self, bytes: usize) {
        if self.workspace.len() < bytes {
            self.workspace.resize(bytes, 0);
        }
    }
}
