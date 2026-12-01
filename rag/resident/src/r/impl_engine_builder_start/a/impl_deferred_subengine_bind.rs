use crate::g::deferred_subengine::DeferredSubengine;
use crate::f::subengine::Subengine;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::PoisonError;

impl DeferredSubengine {
    pub(crate) fn bind(&self, s: Arc<dyn Subengine>) {
        *self.inner.write().unwrap_or_else(PoisonError::into_inner) = Some(s);
    }
}
