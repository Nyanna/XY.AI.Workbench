use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::a::task_result_kind::TaskResultKind;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;
use crate::a::task_result_kind::TaskResultKind::Embeddings;
use crate::a::task_result_kind::TaskResultKind::EntryRefs;
use crate::a::task_result_kind::TaskResultKind::Hits;
use std::option::Option::None;
use std::option::Option::Some;
use crate::c::resident_task::ResidentTask::File;
impl ResidentTask {
    /// `dim` is the model dimension; it is only used for embeddings without an index target.
    pub(crate) fn result_kind(&self, dim: usize) -> TaskResultKind {
        match self {
            Embed { target: Some(_), .. } | File { .. } => EntryRefs,
            Embed { target: None, .. } => Embeddings { dim },
            Search { .. } => Hits,
        }
    }
}
