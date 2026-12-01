use crate::c::retired_table::RetiredTable;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;

impl TableSwap {
    pub(crate) fn retired_count(&self) -> usize {
        lock(&self.retired).len()
    }
}
