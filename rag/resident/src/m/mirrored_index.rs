use crate::d::index::Index;
use crate::l::inner_state::InnerState;
use std::sync::Arc;

/// Forwards every call; adds the bind of GPU-built entries after a write.
pub(crate) struct MirroredIndex {
    pub(crate) inner: Arc<InnerState>,
    pub(crate) base: Arc<dyn Index>,
}
