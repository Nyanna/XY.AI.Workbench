use crate::c::task_result::TaskResult;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;
use crate::c::task_result::TaskResult::Embeddings;

impl TaskResult {
    pub(crate) fn as_embeddings(&self) -> Option<&[Vec<f32>]> {
        match self {
            Embeddings(v) => Some(v),
            _ => None,
        }
    }
}
