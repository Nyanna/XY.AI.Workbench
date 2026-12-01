use crate::a::encoder_error::EncoderError;
use std::result::Result;

pub(crate) type TaskOutcome = Result<(), EncoderError>;
