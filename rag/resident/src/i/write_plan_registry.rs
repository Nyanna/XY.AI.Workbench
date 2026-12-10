use crate::h::pending_write_plan::PendingWritePlan;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

/// Write plans of embedding tasks with an index target, keyed by task id. Clones share the plans.
#[derive(Clone)]
pub(crate) struct WritePlanRegistry {
    pub(crate) plans: Arc<Mutex<HashMap<TaskId, PendingWritePlan>>>,
}
