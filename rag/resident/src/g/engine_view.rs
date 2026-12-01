use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct EngineView {
    pub(crate) name: String,
    pub(crate) engine: Arc<dyn Subengine>,
    pub(crate) queues: Vec<QueueKind>,
    pub(crate) offers: Vec<ResourceKind>,
}
