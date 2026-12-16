use std::boxed::Box;
use std::error::Error;
use std::marker::Send;
use std::marker::Sync;

pub(crate) type ScorerError = Box<dyn Error + Send + Sync>;
