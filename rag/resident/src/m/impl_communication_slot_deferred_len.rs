use crate::l::communication_slot::CommunicationSlot;
use crate::b::embedding_write::EmbeddingWrite;

impl CommunicationSlot {
    /// Writes held over for the next slot.
    pub(crate) fn deferred_len(&self) -> usize {
        self.deferred.len()
    }
}
