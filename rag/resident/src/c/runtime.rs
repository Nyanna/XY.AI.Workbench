use crate::a::stamp_counter::StampCounter;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;

pub(crate) struct Runtime {
    pub(crate) counter: Arc<StampCounter>,
    pub(crate) signal: Arc<StampSignal>,
}
