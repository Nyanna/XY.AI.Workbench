use crate::e::lane::Lane;

impl Lane {
    pub(crate) fn workspace_mut(&mut self) -> &mut [u8] {
        &mut self.workspace
    }
}
