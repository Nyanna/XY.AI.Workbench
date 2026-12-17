use crate::c::model_descriptor::ModelDescriptor;
use crate::a::profile_selector::ProfileSelector;
use crate::g::resource_calibration::ResourceCalibration;
use std::sync::Arc;

pub(crate) struct EncoderProfiles {
    pub(crate) cache: ResourceCalibration,
    pub(crate) model: Arc<ModelDescriptor>,
    pub(crate) fp16: bool,
    pub(crate) selector: ProfileSelector,
}
