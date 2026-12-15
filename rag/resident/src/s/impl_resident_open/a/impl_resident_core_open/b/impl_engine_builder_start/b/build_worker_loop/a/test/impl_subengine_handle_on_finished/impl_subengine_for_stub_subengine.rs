use crate::c::capability_set::CapabilitySet;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_subengine_handle_on_finished::tests::stub_subengine::StubSubengine;
use crate::f::subengine::Subengine;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl Subengine for StubSubengine {
    fn activate(&self) -> Result<(), String> {
        Ok(())
    }

    fn announce(&self, _req: &ResourceRequirements) {}

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        Vec::new()
    }

    fn is_loaded(&self, _kind: ResourceKind, _model: Option<&ModelId>) -> bool {
        false
    }

    fn name(&self) -> String {
        self.name.to_string()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        Vec::new()
    }

    fn start(&self) -> Result<(), String> {
        self.starts.fetch_add(1, SeqCst);
        Ok(())
    }
}
