use crate::l::inner_state::InnerState;
use std::sync::Arc;

pub(crate) struct ManagerMappingSource {
    pub(crate) inner: Arc<InnerState>,
}
