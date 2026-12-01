use crate::d::lease_resource::LeaseResource;
use std::marker::Send;
use std::marker::Sized;
use std::marker::Sync;

/// Resource handle that executes nodes.
pub(crate) trait ResourceExec: Sized + Send + Sync + 'static {
    /// The claimed queue entry, normally `queue::Claim<M, P, (), ()>`.
    type Entry: Send + 'static;

    /// Non-blocking. True iff a further entry could be accepted right now.
    fn has_capacity(&self) -> bool;

    /// Takes over the claim and the lease and holds both until the work is finished.
    /// CPU resources run synchronously on the calling thread; GPU resources only launch.
    fn execute(&self, entry: Self::Entry, lease: LeaseResource<Self>);
}
