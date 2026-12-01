use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;

pub(crate) struct FakeIndexManagerTest {
    pub(crate) signal: Arc<StampSignal>,
}
