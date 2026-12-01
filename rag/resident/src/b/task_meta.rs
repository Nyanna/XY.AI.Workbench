use crate::a::resource_kind::ResourceKind;
use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;

/// Task-queue metadata: the task params and the resource kind of the task's first operation, if known.
/// The Processor does not interpret either.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TaskMeta {
    pub(crate) params: TaskParams,
    pub(crate) first_kind: Option<ResourceKind>,
}
