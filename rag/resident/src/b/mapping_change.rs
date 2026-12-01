use crate::a::epoch::Epoch;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;

/// Runs in the gap after the owning table is published; the argument is that table's epoch.
pub(crate) type MappingChange = Box<dyn FnOnce(Epoch) + Send>;
