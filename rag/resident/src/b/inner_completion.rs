use crate::a::slot_completion::SlotCompletion;
use std::collections::HashMap;
use std::default::Default;

#[derive(Debug, Default)]
pub(crate) struct InnerCompletion {
    pub(crate) next_id: u64,
    pub(crate) slots: HashMap<u64, SlotCompletion>,
}
