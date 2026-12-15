use crate::d::load_ticket::LoadTicket;
use crate::c::resource_struct::Resource;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<H> LoadTicket<H> {
    pub(crate) fn new(resource: Arc<Resource<H>>, task_id: u64, epoch: u64) -> Self {
        Self {
            resource,
            task_id,
            epoch,
            armed: true,
        }
    }
}
