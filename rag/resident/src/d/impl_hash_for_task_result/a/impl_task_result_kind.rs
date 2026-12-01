use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::result_kind::ResultKind;
use crate::c::task_result::TaskResult;

impl TaskResult {
    pub(crate) fn kind(&self) -> ResultKind {
        match self {
            TaskResult::Embeddings(_) => ResultKind::Embeddings,
            TaskResult::EntryRefs(_) => ResultKind::EntryRefs,
            TaskResult::Hits(_) => ResultKind::Hits,
            TaskResult::Scores(_) => ResultKind::Scores,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_task_result_kind.rs"]
mod tests;
