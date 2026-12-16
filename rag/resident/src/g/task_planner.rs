use std::error::Error as errorError;
use crate::b::planned_op::PlannedOp;
use crate::f::task::Task;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait TaskPlanner<D, T, E, O, V>: Send + Sync {
    type Error: errorError + Send + Sync + 'static;

    fn expand(&self, task: &Task<D, T, E>) -> Result<Vec<PlannedOp<O, V>>, Self::Error>;
}
