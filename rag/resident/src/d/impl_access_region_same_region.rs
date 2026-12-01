use crate::c::access_region::AccessRegion;
use std::sync::Arc;

impl AccessRegion {
    /// True if both handles reference the same backend.
    pub(crate) fn same_region(&self, other: &AccessRegion) -> bool {
        Arc::ptr_eq(&self.backend, &other.backend)
    }
}
