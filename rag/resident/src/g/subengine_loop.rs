use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::init_starter::InitStarter;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::resource_registry::ResourceRegistry;
use crate::f::resource_resolver::ResourceResolver;
use crate::f::resource_slot::ResourceSlot;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>,
{
    pub(crate) own: Arc<Queue<M, P, (), ()>>,
    pub(crate) shared: Option<Arc<Queue<M, P, (), ()>>>,
    pub(crate) registry: Arc<ResourceRegistry<H>>,
    pub(crate) slots: Vec<ResourceSlot>,
    pub(crate) resolver: ResourceResolver,
    pub(crate) filter: PullFilter<M>,
    pub(crate) init: InitStarter<H>,
}
