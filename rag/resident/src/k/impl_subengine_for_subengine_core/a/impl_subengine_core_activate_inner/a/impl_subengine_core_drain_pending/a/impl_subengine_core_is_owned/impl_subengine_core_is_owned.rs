use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;

impl SubengineCore {
    pub(crate) fn is_owned(st: &StateSubengine, req: &ResourceRequirements) -> bool {
        match req.kind() {
            Encoder => {
                match req.model() {
                    Some(m) => st.encoders.iter().any(|(id, _)| id == m),
                    None => !st.encoders.is_empty(),
                }
            }
            Scorer => st.scorer,
            Index => {
                match req.index() {
                    Some(i) => st.segments.iter().any(|s| s.index == *i),
                    None => !st.segments.is_empty(),
                }
            }
            _ => false,
        }
    }
}
