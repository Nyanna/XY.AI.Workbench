use crate::d::lease_resource::LeaseResource;
use std::sync::Arc;

impl<H> LeaseResource<H> {
    pub(crate) fn handle(&self) -> &Arc<H> {
        &self.handle
    }
}
