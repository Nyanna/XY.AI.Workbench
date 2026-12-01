use crate::a::epoch::Epoch;
use crate::d::published::Published;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;

impl TableSwap {
    pub(crate) fn published_epoch(&self) -> Epoch {
        lock(&self.state).epoch
    }
}
