use crate::c::claim_queue::ClaimQueue;
use crate::a::closed_gate::ClosedGate;
use crate::a::expand_step::ExpandStep;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;

impl<D, T, E, V, R, OE> ExpandStep for Expansion<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    fn expand_next(&mut self) -> bool {
        self.expand_with_hints(&[])
    }

    fn expand_with_hints(&mut self, gpu_idle: &[ResourceKind]) -> bool {
        if self.gate.is_closed() {
            return false;
        }
        let Some(processor) = self.processor.upgrade() else {
            return false;
        };
        let queue = processor.task_queue();
        let mut underserved = self.control.underserved();
        underserved.extend_from_slice(gpu_idle);
        let preferred = if underserved.is_empty() {
            None
        } else {
            queue.take_where(|m| m.first_kind.is_some_and(|k| underserved.contains(&k)))
        };
        let Some(mut claim) = preferred.or_else(|| queue.take()) else {
            return false;
        };
        if let Some(task) = claim.take_payload() {
            self.expand_task(&task);
        }
        claim.complete(Ok(()));
        true
    }
}
