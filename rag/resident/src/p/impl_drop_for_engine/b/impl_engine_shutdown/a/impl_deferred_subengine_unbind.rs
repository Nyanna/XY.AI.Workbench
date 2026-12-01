use crate::g::deferred_subengine::DeferredSubengine;
use std::mem::drop;
use std::sync::PoisonError;

impl DeferredSubengine {
    pub(crate) fn unbind(&self) {
        let old = self.inner.write().unwrap_or_else(PoisonError::into_inner).take();
        drop(old);
    }
}
