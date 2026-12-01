use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::i::impl_feed_step_for_arc::a::impl_subengine_loop_run_iteration::a::iteration_state::IterationState;
use crate::e::resource_exec::ResourceExec;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn all_busy(&self, state: &IterationState) -> bool {
        !self.slots.is_empty() && self.slots.iter().all(|slot| state.busy.contains(&slot.key))
    }
}
