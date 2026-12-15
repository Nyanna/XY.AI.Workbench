use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

pub(crate) type WakeWake = Arc<dyn Fn() + Send + Sync>;
