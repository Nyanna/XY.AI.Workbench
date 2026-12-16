use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::f::step_output::StepOutput;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use crate::q::impl_resident_core_finish::a::task_result_fn::a::floats_to_rows::floats_to_rows;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::d::ram_data::RamData::ScoredHitResult as RamDataScoredHitResult;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::f::step_output::StepOutput::Ram;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Reads the final step output of a task as its result.
pub(crate) fn task_result(
    kind: TaskResultKind,
    output: StepOutput,
) -> Result<TaskResult, ResidentTaskError> {
    let Ram(data) = output else {
        return Err(
            Contract(
                format!(
                    "{kind:?} result is still on the device; the last step must materialize"
                ),
            ),
        );
    };
    match (kind, data) {
        (TaskResultKind::Embeddings { dim }, Floats(floats)) => {
            Ok(TaskResult::Embeddings(floats_to_rows(&floats, dim)?))
        }
        (TaskResultKind::EntryRefs, HitList(hits)) => {
            Ok(TaskResult::EntryRefs(hits.into_iter().map(|(id, _)| id).collect()))
        }
        (TaskResultKind::EntryRefs, RamDataScoredHitResult(scored)) => {
            Ok(
                TaskResult::EntryRefs(
                    scored.hits.into_iter().map(|hit| hit.id).collect(),
                ),
            )
        }
        (TaskResultKind::Hits, HitList(hits)) => {
            Ok(
                TaskResult::Hits(
                    hits
                        .into_iter()
                        .map(|(id, score)| HitResult {
                            id,
                            score,
                            stale: false,
                        })
                        .collect(),
                ),
            )
        }
        (TaskResultKind::Hits, RamDataScoredHitResult(scored)) => {
            Ok(TaskResult::Hits(scored.hits))
        }
        (kind, _) => {
            let expected = match kind {
                TaskResultKind::Embeddings { .. } => "Floats",
                TaskResultKind::EntryRefs | TaskResultKind::Hits => "HitList",
            };
            Err(
                Contract(
                    format!("{kind:?} result expects {expected}"),
                ),
            )
        }
    }
}

#[cfg(test)]
#[path = "test/task_result_fn.rs"]
mod tests;
