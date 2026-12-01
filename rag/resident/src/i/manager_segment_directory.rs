use crate::h::mapping_store::MappingStore;
use std::sync::Arc;

pub(crate) struct ManagerSegmentDirectory {
    pub(crate) store: Arc<MappingStore>,
}
