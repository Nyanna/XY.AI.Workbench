use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::i::impl_feed_step_for_arc::a::impl_subengine_loop_run_iteration::a::iteration_state::IterationState;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
use std::clone::Clone;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::time::Instant;
use std::vec::Vec;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn finish_iteration(&self, state: IterationState, now: Instant) -> IterationOutcome {
        let evicted = self.registry.evict_expired(now);
        let idle = if state.claimed == 0 {
            self.slots
                .iter()
                .filter(|slot| {
                    state.free_observed.contains(&slot.key)
                        && !state.busy.contains(&slot.key)
                })
                .map(|slot| IdleNotice {
                    key: slot.key.clone(),
                    kind: slot.requirements.kind(),
                    requirements: slot.requirements.clone(),
                })
                .collect()
        } else {
            Vec::new()
        };
        IterationOutcome {
            claimed: state.claimed,
            inits_started: state.inits_started,
            idle,
            evicted,
        }
    }
}
