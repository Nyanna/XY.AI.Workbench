use crate::c::capability_set::CapabilitySet;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::resource_state::ResourceState;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_state::ResourceState::Ready;

impl Subengine for GpuSubengine {
    fn activate(&self) -> Result<(), String> {
        self.vram.ensure_arenas().map_err(|e| e.to_string())?;
        self.core.activate()
    }

    fn announce(&self, req: &ResourceRequirements) {
        self.core.announce(req);
    }

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        self.core.capabilities()
    }

    fn is_loaded(&self, kind: ResourceKind, model: Option<&ModelId>) -> bool {
        if !self.offers.contains(&kind) {
            return false;
        }
        if kind != Encoder {
            return self.core.is_loaded(kind, model);
        }
        let models = lock(&self.models);
        match model {
            Some(m) => models.get(m).is_some_and(|key| model_ready(&self.encoders, key)),
            None => models.values().any(|key| model_ready(&self.encoders, key)),
        }
    }

    fn name(&self) -> String {
        self.core.name()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        self.core.offers()
    }

    fn start(&self) -> Result<(), String> {
        self.core.start()
    }
}

fn model_ready(registry: &ResourceRegistry<LoadedEncoder>, key: &str) -> bool {
    registry.state(key) == Some(Ready)
}
