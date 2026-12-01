use crate::c::model_descriptor::ModelDescriptor;
use std::option::Option;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct CountingFactory {
    pub(crate) calls: Arc<AtomicUsize>,
    pub(crate) source: ModelDescriptor,
    pub(crate) fail: Option<String>,
}
