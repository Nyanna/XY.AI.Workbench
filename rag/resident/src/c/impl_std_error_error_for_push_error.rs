use crate::b::push_error::PushError;
use std::fmt;
use std::error::Error;
use std::fmt::Debug;

impl<T: Debug> Error for PushError<T> {}
