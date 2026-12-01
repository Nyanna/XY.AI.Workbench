use crate::e::lane::Lane;

impl Lane {
    pub(crate) fn params_mut(&mut self) -> &mut [u8] {
        &mut self.params
    }
}
