use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::a::task_result_kind::TaskResultKind;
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
