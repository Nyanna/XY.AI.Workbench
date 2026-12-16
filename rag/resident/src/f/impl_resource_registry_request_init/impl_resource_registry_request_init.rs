use crate::a::resource_state::ResourceState::Uninitialized;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
use crate::e::init_request::InitRequest;
use crate::b::inner_resource::InnerResource;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use log::debug;
use log::error;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::Some;
use std::time::Instant;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    /// Never blocks and never touches tasks. `task_id` is only used for logging.
    pub(crate) fn request_init(&self, key: &str, task_id: u64, now: Instant) -> InitRequest<H> {
        let Some(resource) = self.find(key) else {
            return Unavailable;
        };
        let mut inner = resource.inner.lock();
        if !inner.enabled {
            return Unavailable;
        }
        match inner.state {
            ResourceState::Ready => {
                let Some(handle) = inner.handle.clone() else {
                    error!(
                        "resource {key}: state Ready without handle (task {task_id})"
                    );
                    inner.state = Uninitialized;
                    return Unavailable;
                };
                inner.in_use += 1;
                inner.last_used = Some(now);
                drop(inner);
                InitRequest::Ready(LeaseResource {
                    handle,
                    resource: Some(resource),
                })
            }
            ResourceState::Loading => InitRequest::Loading,
            ResourceState::Backoff => {
                let until = inner.backoff_until.unwrap_or(now);
                if now < until {
                    return InitRequest::Backoff { until };
                }
                let epoch = Self::begin_load(&mut inner);
                drop(inner);
                debug!("resource {key}: retry after backoff started by task {task_id}");
                Started(LoadTicket::new(resource, task_id, epoch))
            }
            Uninitialized => {
                let epoch = Self::begin_load(&mut inner);
                drop(inner);
                debug!("resource {key}: load started by task {task_id}");
                Started(LoadTicket::new(resource, task_id, epoch))
            }
        }
    }
}
