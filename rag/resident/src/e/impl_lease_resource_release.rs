use crate::d::lease_resource::LeaseResource;
use crate::c::resource_struct::Resource;
use std::option::Option::Some;
use std::time::Instant;

impl<H> LeaseResource<H> {
    /// Ends the use and sets `last_used = now`.
    pub(crate) fn release(mut self, now: Instant) {
        if let Some(resource) = self.resource.take() {
            resource.release_use(Some(now));
        }
    }
}
