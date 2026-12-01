use crate::f::subengine::Subengine;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::sync::RwLock;

/// A sub-engine created after the Processor exists; forwards to the bound instance.
pub(crate) struct DeferredSubengine {
    pub(crate) name: String,
    pub(crate) inner: RwLock<Option<Arc<dyn Subengine>>>,
}
