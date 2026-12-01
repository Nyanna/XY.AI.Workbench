use crate::f::finished_lane::FinishedLane;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::sync::Arc;

/// `Err(lane)`: the tag does not belong to this sub-engine and the lane is returned unchanged.
pub(crate) type FinishedRouter = Arc<
    dyn Fn(FinishedLane) -> Result<(), FinishedLane> + Send + Sync,
>;
