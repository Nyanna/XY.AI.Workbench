use crate::a::root_slot::RootSlot;
use crate::g::table_swap::TableSwap;

impl TableSwap {
    pub(crate) fn root_value(&self) -> u64 {
        self.root.load_acquire()
    }
}
