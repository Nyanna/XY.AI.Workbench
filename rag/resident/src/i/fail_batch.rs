use crate::b::complete_error::CompleteError;
use crate::f::task::Task;
use log::error;
use log::warn;
use std::ops::Fn;
use std::result::Result::Err;
use std::vec::Vec;

/// Writes `Err(make_err(reason))` into every task of the batch. Returns the
/// tasks whose completion was rejected.
pub(crate) fn fail_batch<D, T, E>(
    batch: &[(u64, Task<D, T, E>)],
    reason: &str,
    make_err: impl Fn(&str) -> E,
) -> Vec<(u64, CompleteError)> {
    let mut rejected = Vec::new();
    for (task_id, task) in batch {
        error!("task {task_id} failed: {reason}");
        if let Err(error) = task.complete(Err(make_err(reason))) {
            warn!("task {task_id}: completing with error rejected: {error:?}");
            rejected.push((*task_id, error));
        }
    }
    rejected
}

#[cfg(test)]
#[path = "test/fail_batch.rs"]
mod tests;
