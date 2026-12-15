use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::init_request::InitRequest;
use crate::i::impl_feed_step_for_arc::a::impl_subengine_loop_run_iteration::a::iteration_state::IterationState;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::subengine_loop::SubengineLoop;
use log::debug;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Instant;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    /// Executes at most one batch for `key`.
    pub(crate) fn serve_key(
        &self,
        queue: &Queue<M, P, (), ()>,
        key: &ResourceKey,
        now: Instant,
        state: &mut IterationState,
    ) {
        match self.registry.request_init(key, 0, now) {
            Ready(lease) => {
                let handle = Arc::clone(lease.handle());
                if !handle.has_capacity() {
                    debug!("resource {key}: no capacity, marked busy");
                    state.busy.insert(key.clone());
                    return;
                }
                state.free_observed.insert(key.clone());
                match queue.take_where(|meta| self.matches(meta, key)) {
                    Some(claim) => {
                        handle.execute(claim, lease);
                        state.claimed += 1;
                    }
                    None => debug!("resource {key}: no claimable entry"),
                }
            }
            Started(ticket) => {
                debug!("resource {key}: lazy init started");
                (self.init)(ticket);
                state.inits_started += 1;
            }
            Loading => debug!("resource {key}: loading, skipped"),
            Backoff { until } => {
                debug!("resource {key}: in backoff until {until:?}, skipped");
            }
            Unavailable => debug!("resource {key}: unavailable, skipped"),
        }
    }
}
