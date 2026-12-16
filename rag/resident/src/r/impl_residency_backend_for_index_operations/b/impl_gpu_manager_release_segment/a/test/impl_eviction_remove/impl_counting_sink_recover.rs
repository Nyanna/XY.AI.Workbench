use std::sync::atomic::Ordering::SeqCst;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;

impl CountingSink {
    pub(crate) fn recover(&self) {
        self.remaining.store(i64::MAX, SeqCst);
    }
}
