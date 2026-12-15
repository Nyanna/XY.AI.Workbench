use crate::c::capability_set::CapabilitySet;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_key::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::resource_state::ResourceState;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::f::encoder_key_of::encoder_key_of;
use crate::f::tokenizer_key_of::tokenizer_key_of;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Normalizer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::a::resource_state::ResourceState::Ready;

impl Subengine for CpuSubengine {
    fn activate(&self) -> Result<(), String> {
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
        match kind {
            Encoder => {
                any_ready(&self.encoders, &self.model_keys(model, encoder_key_of))
            }
            Tokenizer | Normalizer => {
                any_ready(&self.tokenizers, &self.model_keys(model, tokenizer_key_of))
            }
            _ => self.core.is_loaded(kind, model),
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

fn any_ready<H: Send + Sync + 'static>(
    registry: &ResourceRegistry<H>,
    keys: &[ResourceKey],
) -> bool {
    keys.iter().any(|k| registry.state(k) == Some(Ready))
}
