use crate::f::subengine::Subengine;
use crate::j::subengine_handle::SubengineHandle;
use std::sync::Arc;

impl SubengineHandle {
    pub(crate) fn subengine(&self) -> &Arc<dyn Subengine> {
        &self.subengine
    }
}
