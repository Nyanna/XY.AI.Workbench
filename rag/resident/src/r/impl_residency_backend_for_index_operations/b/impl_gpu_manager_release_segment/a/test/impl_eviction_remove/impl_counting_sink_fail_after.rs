use std::sync::atomic::Ordering::SeqCst;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;

impl CountingSink {
    pub(crate) fn fail_after(&self, writes: i64) {
        self.remaining.store(writes, SeqCst);
    }
}
