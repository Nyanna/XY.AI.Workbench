use crate::c::claim_queue::ClaimQueue;
use crate::a::closed_gate::ClosedGate;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::p::impl_drop_for_engine::a::shutdown_report::ShutdownReport;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;
use crate::d::worker_pool::WorkerPool;
use crate::a::lock::lock;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Ordered shutdown, idempotent, blocking. Ok = positive feedback.
    pub(crate) fn shutdown(&self) -> Result<ShutdownReport, EngineError> {
        let mut done = lock(&self.shutdown_done);
        if *done {
            return Ok(ShutdownReport {
                cancelled_tasks: 0,
            });
        }
        self.gate.close();
        let pool = lock(&self.pool).take();
        if let Some(pool) = &pool {
            pool.stop();
        }
        drop(pool);
        let mut cancelled = 0;
        let mut failures: Vec<String> = Vec::new();
        while let Some(mut claim) = self.processor.task_queue().take() {
            if let Some(task) = claim.take_payload() {
                match catch_unwind(AssertUnwindSafe(|| task.cancel())) {
                    Ok(_) => {}
                    Err(_) => failures.push("cancelling a task panicked".to_string()),
                }
            }
            claim.complete(Ok(()));
            cancelled += 1;
        }
        lock(&self.subengines).clear();
        for wrapper in &self.deferred {
            wrapper.unbind();
        }
        *done = true;
        if failures.is_empty() {
            Ok(ShutdownReport {
                cancelled_tasks: cancelled,
            })
        } else {
            Err(EngineError::ShutdownFailed(failures.join("; ")))
        }
    }
}
