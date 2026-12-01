use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

/// Pushes the payload of a follow-up step. `placement` is `None` for nodes that a continuation
/// handler created at run time; the implementation determines their placement itself.
pub(crate) trait FollowUpSink<M, P>: Send + Sync {
    fn submit(&self, placement: Option<M>, payload: P);
}
