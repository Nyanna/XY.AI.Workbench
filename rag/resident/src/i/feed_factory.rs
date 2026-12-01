use crate::h::feed_step::FeedStep;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;
use std::vec::Vec;

/// Builds a fresh set of feed steps for one worker.
pub(crate) type FeedFactory = Arc<dyn Fn() -> Vec<Box<dyn FeedStep>> + Send + Sync>;
