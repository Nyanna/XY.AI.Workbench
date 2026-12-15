use crate::c::resource_struct::Resource;
use std::option::Option;
use std::sync::Arc;

/// Marks the resource as in use. Dropping it ends the use.
pub(crate) struct LeaseResource<H> {
    pub(crate) handle: Arc<H>,
    pub(crate) resource: Option<Arc<Resource<H>>>,
}
