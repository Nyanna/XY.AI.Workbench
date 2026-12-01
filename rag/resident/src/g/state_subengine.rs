use crate::c::index_segment::IndexSegment;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::shared_lane::SharedLane;
use std::default::Default;
use std::sync::Arc;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct StateSubengine {
    pub(crate) pending: Vec<ResourceRequirements>,
    pub(crate) encoders: Vec<(ModelId, Arc<LoadedEncoder>)>,
    pub(crate) scorer: bool,
    pub(crate) segments: Vec<IndexSegment>,
    pub(crate) lanes: Vec<(LaneKind, SharedLane)>,
    pub(crate) active: bool,
}
