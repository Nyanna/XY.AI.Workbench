use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;

pub(crate) struct FakeIndexManager {
    pub(crate) entries: usize,
    pub(crate) signal: Arc<StampSignal>,
}
