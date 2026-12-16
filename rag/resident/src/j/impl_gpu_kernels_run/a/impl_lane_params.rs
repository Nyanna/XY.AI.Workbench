use crate::e::lane::Lane;

impl Lane {
    pub(crate) fn params(&self) -> &[u8] {
        &self.params
    }
}
