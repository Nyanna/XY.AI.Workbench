use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;
use std::error::Error;

pub(crate) type ScorerError = Box<dyn Error + Send + Sync>;
