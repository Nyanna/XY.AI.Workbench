use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::floats_to_rows::floats_to_rows;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::task_result_kind::TaskResultKind;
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
    let StepOutput::Ram(data) = output else {
        return Err(
            ResidentTaskError::Contract(
                format!(
                    "{kind:?} result is still on the device; the last step must materialize"
                ),
            ),
        );
    };
    match (kind, data) {
        (TaskResultKind::Embeddings { dim }, RamData::Floats(floats)) => {
            Ok(TaskResult::Embeddings(floats_to_rows(&floats, dim)?))
        }
        (TaskResultKind::EntryRefs, RamData::HitList(hits)) => {
            Ok(TaskResult::EntryRefs(hits.into_iter().map(|(id, _)| id).collect()))
        }
        (TaskResultKind::EntryRefs, RamData::ScoredHitResult(scored)) => {
            Ok(
                TaskResult::EntryRefs(
                    scored.hits.into_iter().map(|hit| hit.id).collect(),
                ),
            )
        }
        (TaskResultKind::Hits, RamData::HitList(hits)) => {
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
        (TaskResultKind::Hits, RamData::ScoredHitResult(scored)) => {
            Ok(TaskResult::Hits(scored.hits))
        }
        (kind, _) => {
            let expected = match kind {
                TaskResultKind::Embeddings { .. } => "Floats",
                TaskResultKind::EntryRefs | TaskResultKind::Hits => "HitList",
            };
            Err(
                ResidentTaskError::Contract(
                    format!("{kind:?} result expects {expected}"),
                ),
            )
        }
    }
}
#[cfg(test)]
#[path = "test/task_result.rs"]
mod tests;
