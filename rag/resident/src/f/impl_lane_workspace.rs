use crate::e::lane::Lane;

impl Lane {
    pub(crate) fn workspace(&self) -> &[u8] {
        &self.workspace
    }
}
