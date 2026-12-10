use crate::f::finished_lane::FinishedLane;
use crate::j::subengine_handle::SubengineHandle;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;

impl SubengineHandle {
    pub(crate) fn on_aborted(&self, lane: FinishedLane) -> Result<(), FinishedLane> {
        match &self.on_aborted {
            Some(router) => router(lane),
            None => (self.on_finished)(lane),
        }
    }
}
