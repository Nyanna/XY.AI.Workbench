use crate::j::engine_payload::EnginePayload;
use crate::k::batch_probe::BatchProbe;
use crate::t::batch_info_for::batch_info_for;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::sync::Arc;

/// Sets the batch information of follow-up steps, so that Embedding steps batch by token length.
pub(crate) fn resident_batch_probe() -> BatchProbe<ResidentTask, ResidentTaskError> {
    Arc::new(|payload: &EnginePayload<ResidentTask, ResidentTaskError>| {
        batch_info_for(&payload.node.operation, &payload.node.input)
    })
}

#[cfg(test)]
#[path = "test/resident_batch_probe.rs"]
mod tests;
