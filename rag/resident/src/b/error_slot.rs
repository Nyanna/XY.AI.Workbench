use crate::a::encoder_error::EncoderError;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) type ErrorSlot = Arc<Mutex<Option<EncoderError>>>;
