use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::g::table_swap::TableSwap;

impl FxEviction {
    pub(crate) fn reclaim_all(&self) -> usize {
        self.ev.reclaim(self.swap.min_reader_epoch())
    }
}
