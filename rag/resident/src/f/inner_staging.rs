use crate::e::slot_staging::SlotStaging;
use std::vec::Vec;

pub(crate) struct InnerStaging {
    pub(crate) slots: Vec<SlotStaging>,
    pub(crate) last: usize,
    pub(crate) next_seq: u64,
}
