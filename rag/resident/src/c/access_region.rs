use crate::b::region_backend::RegionBackend;
use std::clone::Clone;
use std::sync::Arc;

/// Cheaply clonable handle to a region. Clones refer to the same bytes.
#[derive(Debug, Clone)]
pub(crate) struct AccessRegion {
    pub(crate) backend: Arc<dyn RegionBackend>,
}
