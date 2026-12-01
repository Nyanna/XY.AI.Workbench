use crate::l::communication_slot::CommunicationSlot;
use std::option::Option::None;

impl CommunicationSlot {
    pub(crate) fn detach_index(&mut self) {
        self.index = None;
    }
}
