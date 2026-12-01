use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;

impl IndexManager {
    pub(crate) fn index_id(&self) -> &IndexId {
        &self.index_id
    }
}
