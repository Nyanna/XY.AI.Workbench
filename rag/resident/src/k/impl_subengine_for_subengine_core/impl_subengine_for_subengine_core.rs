use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::c::capability_set::CapabilitySet;
use crate::c::index_segment::IndexSegment;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::state_subengine::StateSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl Subengine for SubengineCore {
    fn activate(&self) -> Result<(), String> {
        self.activate_inner().map_err(|e| e.to_string())
    }

    fn announce(&self, req: &ResourceRequirements) {
        let mut st = lock(&self.state);
        if !st.pending.contains(req) {
            st.pending.push(req.clone());
        }
    }

    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)> {
        let mut out = vec![(self.cfg.own_queue, self.cfg.own_capabilities.clone())];
        if !self.cfg.shared_capabilities.is_empty() {
            out.push((Shared, self.cfg.shared_capabilities.clone()));
        }
        out
    }

    fn is_loaded(&self, kind: ResourceKind, model: Option<&ModelId>) -> bool {
        if !self.cfg.offers.contains(&kind) {
            return false;
        }
        let st = lock(&self.state);
        match kind {
            Encoder => {
                match model {
                    Some(m) => st.encoders.iter().any(|(id, _)| id == m),
                    None => !st.encoders.is_empty(),
                }
            }
            Scorer => st.scorer && self.scorer_kernel_resident(),
            Index => !st.segments.is_empty(),
            _ => st.active,
        }
    }

    fn name(&self) -> String {
        self.cfg.name.clone()
    }

    fn offers(&self) -> Vec<ResourceKind> {
        self.cfg.offers.clone()
    }

    fn start(&self) -> Result<(), String> {
        Ok(())
    }
}
