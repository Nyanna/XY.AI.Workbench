use crate::c::resource_struct::Resource;
use std::sync::Arc;

#[must_use]
pub(crate) struct LoadTicket<H> {
    pub(crate) resource: Arc<Resource<H>>,
    pub(crate) task_id: u64,
    pub(crate) epoch: u64,
    pub(crate) armed: bool,
}
