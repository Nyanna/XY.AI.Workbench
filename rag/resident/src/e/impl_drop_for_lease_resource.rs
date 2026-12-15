use crate::d::lease_resource::LeaseResource;
use crate::c::resource_struct::Resource;
use std::ops::Drop;
use std::option::Option::None;
use std::option::Option::Some;

impl<H> Drop for LeaseResource<H> {
    fn drop(&mut self) {
        if let Some(resource) = self.resource.take() {
            resource.release_use(None);
        }
    }
}
