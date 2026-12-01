use crate::b::push_error::PushError;
use std::fmt;

impl<T: fmt::Debug> std::error::Error for PushError<T> {}
