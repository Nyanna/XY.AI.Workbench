use crate::c::claim_queue::ClaimQueue;
use crate::h::feed_step::FeedStep;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::b::inner_resource::InnerResource;
use crate::g::iteration_outcome::IterationOutcome;
use crate::c::resource::Resource;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
use crate::a::resource_state::ResourceState;
use crate::g::subengine_loop::SubengineLoop;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;
use std::time::Instant;
use crate::a::resource_state::ResourceState::Ready;

impl<M, P, H> FeedStep for Arc<SubengineLoop<M, P, H>>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    fn feed(&mut self, now: Instant) -> IterationOutcome {
        self.run_iteration(now)
    }

    fn has_idle_capacity(&self, kind: ResourceKind) -> bool {
        self.slots.iter().filter(|slot| slot.requirements.kind() == kind).any(|slot| {
            self.registry.find(&slot.key).is_some_and(|resource| {
                let inner = resource.inner.lock();
                inner.enabled && inner.state == Ready
                    && inner.handle.as_ref().is_some_and(|handle| handle.has_capacity())
            })
        })
    }
}
