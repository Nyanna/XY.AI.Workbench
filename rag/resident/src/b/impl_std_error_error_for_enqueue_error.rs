use std::error::Error;
use crate::a::enqueue_error::EnqueueError;

impl Error for EnqueueError {}
