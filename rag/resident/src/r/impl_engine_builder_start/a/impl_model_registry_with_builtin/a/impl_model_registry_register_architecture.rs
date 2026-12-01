use crate::d::encoder_factory::EncoderFactory;
use crate::e::model_registry::ModelRegistry;
use std::convert::Into;
use std::option::Option;
use std::string::String;
use std::sync::Arc;

impl ModelRegistry {
    pub(crate) fn register_architecture(
        &mut self,
        architecture: impl Into<String>,
        factory: Arc<dyn EncoderFactory>,
    ) -> Option<Arc<dyn EncoderFactory>> {
        self.factories.insert(architecture.into(), factory)
    }
}
