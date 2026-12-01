use crate::f::finished_lane::FinishedLane;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnMut;

/// Handler for a finished GPU lane. Called on the worker thread, in poll order.
pub(crate) type FinishedHandler = Box<dyn FnMut(FinishedLane) + Send>;
