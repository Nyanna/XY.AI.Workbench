use crate::c::task_result::TaskResult::Hits;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl TaskResult {
    pub(crate) fn as_hits(&self) -> Option<&[HitResult]> {
        match self {
            Hits(v) => Some(v),
            _ => None,
        }
    }
}
