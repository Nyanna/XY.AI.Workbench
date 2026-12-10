use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;

pub(crate) type Notify = Box<dyn FnOnce() + Send>;
