use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

/// Pull filter on the node metadata. `false` skips the node.
pub(crate) type PullFilter<M> = Arc<dyn Fn(&M) -> bool + Send + Sync>;
