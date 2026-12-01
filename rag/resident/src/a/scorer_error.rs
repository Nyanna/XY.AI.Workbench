use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;

pub(crate) type ScorerError = Box<dyn std::error::Error + Send + Sync>;
