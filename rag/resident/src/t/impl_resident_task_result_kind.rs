use crate::t::resident_task::ResidentTask;
use crate::t::task_result_kind::TaskResultKind;
use std::option::Option::None;
use std::option::Option::Some;

impl ResidentTask {
    /// `dim` is the model dimension; it is only used for embeddings without an index target.
    pub(crate) fn result_kind(&self, dim: usize) -> TaskResultKind {
        match self {
            ResidentTask::Embed { target: Some(_), .. } => TaskResultKind::EntryRefs,
            ResidentTask::Embed { target: None, .. } => TaskResultKind::Embeddings { dim },
            ResidentTask::Search { .. } => TaskResultKind::Hits,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_resident_task_result_kind.rs"]
mod tests;
