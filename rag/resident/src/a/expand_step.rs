use crate::a::resource_kind::ResourceKind;

use std::marker::Send;

/// Expansion of at most one new task per call. Implemented by the engine facade.
pub(crate) trait ExpandStep: Send {
    /// `true`: one task was taken and handled, whether its expansion succeeded or failed.
    /// `false`: no task available. May block only inside the planner (sub-engine activation).
    fn expand_next(&mut self) -> bool;

    fn expand_with_hints(&mut self, _gpu_idle: &[ResourceKind]) -> bool {
        self.expand_next()
    }
}
