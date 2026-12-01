use crate::d::encoder_factory::EncoderFactory;
use std::collections::HashMap;
use std::string::String;
use std::sync::Arc;

pub(crate) struct ModelRegistry {
    pub(crate) factories: HashMap<String, Arc<dyn EncoderFactory>>,
}
