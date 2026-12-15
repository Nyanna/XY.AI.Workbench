use crate::l::communication_slot::CommunicationSlot;
use crate::d::index::Index;
use std::option::Option::Some;
use std::sync::Arc;

impl CommunicationSlot {
    pub(crate) fn attach_index(&mut self, index: Arc<dyn Index>) {
        self.index = Some(index);
    }
}
