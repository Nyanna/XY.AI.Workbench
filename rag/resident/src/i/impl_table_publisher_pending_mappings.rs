use crate::h::table_publisher::TablePublisher;
use crate::a::lock::lock;

impl TablePublisher {
    pub(crate) fn pending_mappings(&self) -> usize {
        lock(&self.pending).len()
    }
}
