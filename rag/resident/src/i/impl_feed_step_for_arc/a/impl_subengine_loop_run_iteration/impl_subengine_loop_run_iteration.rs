use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::i::impl_feed_step_for_arc::a::impl_subengine_loop_run_iteration::a::iteration_state::IterationState;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::time::Instant;
use std::vec::Vec;
impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>,
{
    /// One iteration. Executes at most one batch, so the worker returns to its step after every
    /// batch. Never waits for a lane, never panics by itself.
    pub(crate) fn run_iteration(&self, now: Instant) -> IterationOutcome {
        let mut state = IterationState::default();
        for queue in std::iter::once(&self.own).chain(self.shared.as_ref()) {
            if state.claimed > 0 || self.all_busy(&state) {
                break;
            }
            self.process_queue(queue, now, &mut state);
        }
        self.finish_iteration(state, now)
    }
    fn finish_iteration(&self, state: IterationState, now: Instant) -> IterationOutcome {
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
    pub(crate) fn run_dual_cpu_iteration(&self, now: Instant) -> IterationOutcome {
        let mut state = IterationState::default();
        if let Some(shared) = &self.shared {
            self.process_queue(shared, now, &mut state);
        }
        self.process_queue(&self.own, now, &mut state);
        self.finish_iteration(state, now)
    }
}
