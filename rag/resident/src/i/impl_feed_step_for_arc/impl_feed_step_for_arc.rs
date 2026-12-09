use crate::c::claim_queue::ClaimQueue;
use crate::h::feed_step::FeedStep;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::iteration_outcome::IterationOutcome;
use crate::e::resource_exec::ResourceExec;
use crate::g::subengine_loop::SubengineLoop;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;
use std::time::Instant;
impl<M, P, H> FeedStep for Arc<SubengineLoop<M, P, H>>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>,
{
    fn feed(&mut self, now: Instant) -> IterationOutcome {
        self.run_iteration(now)
    }
    fn feed_dual_cpu(&mut self, now: Instant) -> IterationOutcome {
        self.run_dual_cpu_iteration(now)
    }
}
