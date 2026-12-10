use crate::c::access_region::AccessRegion;
use crate::b::region_backend::RegionBackend;
use std::sync::Arc;

impl AccessRegion {
    pub(crate) fn new(backend: Arc<dyn RegionBackend>) -> AccessRegion {
        AccessRegion { backend }
    }
}

#[cfg(test)]
#[path = "test/impl_access_region_new.rs"]
mod tests;
