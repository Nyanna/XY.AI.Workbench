use crate::c::task_result::TaskResult;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::task_result::TaskResult::Scores;

impl TaskResult {
    pub(crate) fn as_scores(&self) -> Option<&[f32]> {
        match self {
            Scores(v) => Some(v),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_task_result_as_scores.rs"]
mod tests;
