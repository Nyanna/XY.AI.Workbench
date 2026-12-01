use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use std::cmp::PartialEq;

impl Registration {
    pub(crate) fn same_key(&self, other: &Registration) -> bool {
        self.subengine == other.subengine && self.queue == other.queue
            && self.kind == other.kind && self.model == other.model
            && self.index == other.index
    }
}
