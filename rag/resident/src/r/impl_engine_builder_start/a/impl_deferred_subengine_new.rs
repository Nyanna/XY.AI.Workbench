use crate::g::deferred_subengine::DeferredSubengine;
use std::option::Option::None;
use std::string::String;
use std::sync::Arc;
use std::sync::RwLock;

impl DeferredSubengine {
    pub(crate) fn new(name: String) -> Arc<Self> {
        Arc::new(Self {
            name,
            inner: RwLock::new(None),
        })
    }
}
