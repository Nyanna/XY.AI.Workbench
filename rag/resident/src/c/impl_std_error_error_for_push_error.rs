use std::error::Error;
use std::fmt::Debug;
use crate::b::push_error::PushError;

impl<T: Debug> Error for PushError<T> {}
