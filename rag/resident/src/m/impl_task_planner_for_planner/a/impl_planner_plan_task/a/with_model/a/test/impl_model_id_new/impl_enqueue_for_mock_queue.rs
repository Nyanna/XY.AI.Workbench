use crate::b::claim_error_task::ClaimErrorTask;
use crate::b::complete_error::CompleteError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Cancel;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Done;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Fail;

impl Enqueue<Data, Out, String> for MockQueue {
    fn enqueue(
        &self,
        data: Data,
        params: TaskParams,
    ) -> Result<Task<Data, Out, String>, EnqueueError> {
        let n = {
            let mut log = self.log.lock().unwrap();
            let n = log.len();
            if self.fail_at == Some(n) {
                return Err(EnqueueError("full".to_string()));
            }
            log.push((data.clone(), params.clone()));
            n
        };
        let reply = (self.respond)(&data, n);
        let task = Task::new(data, params);
        match reply {
            Done(out) => {
                task.claim().unwrap();
                task.complete(Ok(out)).unwrap();
            }
            Fail(msg) => {
                task.claim().unwrap();
                task.complete(Err(msg.to_string())).unwrap();
            }
            Cancel => {
                assert!(task.cancel());
            }
        }
        Ok(task)
    }
}
