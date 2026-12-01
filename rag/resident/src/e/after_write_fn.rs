use crate::d::event::Event;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;
use std::result::Result;
use std::string::String;

pub(crate) type AfterWriteFn = dyn Fn() -> Result<Option<Event>, String> + Send + Sync;
