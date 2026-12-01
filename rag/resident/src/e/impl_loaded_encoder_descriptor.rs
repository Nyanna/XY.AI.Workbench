use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;

impl LoadedEncoder {
    pub(crate) fn descriptor(&self) -> &ModelDescriptor {
        &self.descriptor
    }
}
