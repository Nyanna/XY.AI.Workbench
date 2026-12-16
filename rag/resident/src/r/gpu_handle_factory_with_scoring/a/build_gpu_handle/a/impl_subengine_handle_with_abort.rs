use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
use crate::j::subengine_handle::SubengineHandle;
use std::option::Option::Some;

impl SubengineHandle {
    pub(crate) fn with_abort(mut self, on_aborted: FinishedRouter) -> Self {
        self.on_aborted = Some(on_aborted);
        self
    }
}
