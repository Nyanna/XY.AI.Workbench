use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;

pub(crate) type JobBackground = Box<dyn FnOnce() + Send + 'static>;
