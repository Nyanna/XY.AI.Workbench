use crate::f::finished_lane::FinishedLane;
use crate::j::subengine_handle::SubengineHandle;
use std::ops::Fn;
use std::result::Result;

impl SubengineHandle {
    /// `Ok(())`: the lane was handled. `Err(lane)`: it belongs to another sub-engine.
    pub(crate) fn on_finished(&self, lane: FinishedLane) -> Result<(), FinishedLane> {
        (self.on_finished)(lane)
    }
}

#[cfg(test)]
#[path = "test/impl_subengine_handle_on_finished.rs"]
mod tests;
