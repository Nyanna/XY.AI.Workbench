use crate::b::persist_error::PersistError;
use std::error::Error;

impl Error for PersistError {}
