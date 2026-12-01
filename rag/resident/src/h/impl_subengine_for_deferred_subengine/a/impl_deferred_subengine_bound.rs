use crate::g::deferred_subengine::DeferredSubengine;
use crate::f::subengine::Subengine;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;
use std::sync::PoisonError;

impl DeferredSubengine {
    pub(crate) fn bound(&self) -> Option<Arc<dyn Subengine>> {
        self.inner.read().unwrap_or_else(PoisonError::into_inner).clone()
    }
}
