use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::init_starter::InitStarter;
use crate::d::load_ticket::LoadTicket;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_resolver::ResourceResolver;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn new(
        own: Arc<Queue<M, P, (), ()>>,
        shared: Option<Arc<Queue<M, P, (), ()>>>,
        registry: Arc<ResourceRegistry<H>>,
        slots: Vec<ResourceSlot>,
        resolver: ResourceResolver,
        filter: PullFilter<M>,
        init: InitStarter<H>,
    ) -> Self {
        Self { own, shared, registry, slots, resolver, filter, init }
    }
}

#[cfg(test)]
#[path = "test/impl_subengine_loop_new.rs"]
mod tests;
