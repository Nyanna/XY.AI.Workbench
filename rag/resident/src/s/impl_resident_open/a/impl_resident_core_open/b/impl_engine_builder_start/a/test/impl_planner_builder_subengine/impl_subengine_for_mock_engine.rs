use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::subengine::Subengine;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::vec::Vec;

impl Subengine for MockEngine {
    fn activate(&self) -> Result<(), String> {
        self.log.lock().unwrap().push(format!("{}:activate", self.name));
        if let Some(reason) = &self.activate_error {
            return Err(reason.clone());
        }
        self.activations.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn announce(&self, req: &ResourceRequirements) {
        self.log
            .lock()
            .unwrap()
            .push(format!("{}:announce:{:?}", self.name, req.kind()));
    }

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        self.caps.clone()
    }

    fn is_loaded(&self, _kind: ResourceKind, _model: Option<&ModelId>) -> bool {
        self.loaded.load(Ordering::SeqCst)
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        self.offers.clone()
    }

    fn start(&self) -> Result<(), String> {
        self.log.lock().unwrap().push(format!("{}:start", self.name));
        if let Some(reason) = &self.start_error {
            return Err(reason.clone());
        }
        self.starts.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}
