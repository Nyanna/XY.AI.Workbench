use crate::c::access_region::AccessRegion;

impl AccessRegion {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
