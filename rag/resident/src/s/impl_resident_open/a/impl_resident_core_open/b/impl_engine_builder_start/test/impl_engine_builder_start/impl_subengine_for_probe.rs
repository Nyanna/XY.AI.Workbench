use crate::c::capability_set::CapabilitySet;
use crate::a::model_id::ModelId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::subengine::Subengine;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Index;
use std::sync::atomic::Ordering::SeqCst;

impl Subengine for Probe {
    fn activate(&self) -> Result<(), String> {
        lock(&self.log).push(format!("{}:activate", self.name));
        self.activations.fetch_add(1, SeqCst);
        let mut blocked = lock(&self.blocked);
        while *blocked {
            let (next, timeout) = self
                .wake
                .wait_timeout(blocked, Duration::from_secs(5))
                .unwrap_or_else(PoisonError::into_inner);
            blocked = next;
            if timeout.timed_out() {
                break;
            }
        }
        Ok(())
    }

    fn announce(&self, _req: &ResourceRequirements) {
        lock(&self.log).push(format!("{}:announce", self.name));
    }

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        vec![(self.queue, CapabilitySet::new())]
    }

    fn is_loaded(&self, kind: ResourceKind, _model: Option<&ModelId>) -> bool {
        kind == Index && self.loaded.load(SeqCst)
    }

    fn name(&self) -> String {
        self.name.clone()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        self.offers.clone()
    }

    fn start(&self) -> Result<(), String> {
        lock(&self.log).push(format!("{}:start", self.name));
        self.start_error.clone().map_or(Ok(()), Err)
    }
}
