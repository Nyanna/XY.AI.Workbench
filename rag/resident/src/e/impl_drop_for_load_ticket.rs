use crate::b::inner_resource::InnerResource;
use crate::d::load_ticket::LoadTicket;
use crate::c::resource::Resource;
use crate::a::resource_state::ResourceState;
use log::debug;
use std::cmp::PartialEq;
use std::ops::Drop;
use crate::a::resource_state::ResourceState::Loading;
use crate::a::resource_state::ResourceState::Uninitialized;

impl<H> Drop for LoadTicket<H> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let mut inner = self.resource.inner.lock();
        if inner.state == Loading && inner.epoch == self.epoch {
            inner.state = Uninitialized;
            debug!(
                "resource {}: ticket of task {} dropped without run", self.resource.key,
                self.task_id
            );
        }
    }
}
