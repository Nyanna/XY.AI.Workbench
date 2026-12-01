#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;
use std::sync::atomic::Ordering;

impl CountingSink {
    pub(crate) fn fail_after(&self, writes: i64) {
        self.remaining.store(writes, Ordering::SeqCst);
    }
}
