use crate::b::inner_resource::InnerResource;
use crate::c::resource_struct::Resource;
use std::option::Option::Some;
use std::option::Option;
use std::time::Instant;

impl<H> Resource<H> {
    pub(crate) fn release_use(&self, now: Option<Instant>) {
        let mut inner = self.inner.lock();
        inner.in_use = inner.in_use.saturating_sub(1);
        if let Some(now) = now {
            inner.last_used = Some(now);
        }
    }
}
