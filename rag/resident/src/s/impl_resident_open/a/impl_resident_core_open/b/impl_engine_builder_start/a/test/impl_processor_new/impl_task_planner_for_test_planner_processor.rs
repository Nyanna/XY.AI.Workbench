use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::p_err::PErr;
use crate::b::planned_op::PlannedOp;
use crate::a::queue_kind::QueueKind;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_new::tests::test_planner_processor::TestPlannerProcessor;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl TaskPlanner<u32, u32, (), u32, u32> for TestPlannerProcessor {
    type Error = PErr;

    fn expand(&self, _t: &Task<u32, u32, ()>) -> Result<Vec<PlannedOp<u32, u32>>, PErr> {
        self.calls.fetch_add(1, SeqCst);
        if self.fail {
            return Err(PErr);
        }
        Ok(
            self
                .kinds
                .iter()
                .enumerate()
                .map(|(i, k)| PlannedOp {
                    kind: *k,
                    meta: i as u32,
                    values: i as u32 * 10,
                })
                .collect(),
        )
    }
}
