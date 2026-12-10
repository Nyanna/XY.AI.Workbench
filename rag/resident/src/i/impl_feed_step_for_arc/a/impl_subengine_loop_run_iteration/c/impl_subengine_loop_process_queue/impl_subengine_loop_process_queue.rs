use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::i::impl_feed_step_for_arc::a::impl_subengine_loop_run_iteration::a::iteration_state::IterationState;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::g::subengine_loop::SubengineLoop;
use std::marker::Send;
use std::marker::Sync;
use std::time::Instant;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn process_queue(
        &self,
        queue: &Queue<M, P, (), ()>,
        now: Instant,
        state: &mut IterationState,
    ) {
        let claimed = state.claimed;
        for key in self.survey(queue) {
            if state.busy.contains(&key) {
                continue;
            }
            self.serve_key(queue, &key, now, state);
            if state.claimed > claimed || self.all_busy(state) {
                return;
            }
        }
    }
}
