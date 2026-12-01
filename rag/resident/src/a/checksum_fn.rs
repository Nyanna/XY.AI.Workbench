use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

pub(crate) type ChecksumFn = Arc<dyn Fn(&[u8], &str, u64, u64) -> u64 + Send + Sync>;
