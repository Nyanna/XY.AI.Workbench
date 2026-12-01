use crate::c::capability_set::CapabilitySet;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::subengine::Subengine;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl Subengine for DeferredSubengine {
    fn activate(&self) -> Result<(), String> {
        self.bound().map_or_else(|| Err("nicht gebunden".to_string()), |s| s.activate())
    }

    fn announce(&self, req: &ResourceRequirements) {
        if let Some(s) = self.bound() {
            s.announce(req);
        }
    }

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        self.bound().map_or_else(Vec::new, |s| s.capabilities())
    }

    fn is_loaded(&self, kind: ResourceKind, model: Option<&ModelId>) -> bool {
        self.bound().is_some_and(|s| s.is_loaded(kind, model))
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        self.bound().map_or_else(Vec::new, |s| s.offers())
    }

    fn start(&self) -> Result<(), String> {
        self.bound().map_or_else(|| Err("nicht gebunden".to_string()), |s| s.start())
    }
}
