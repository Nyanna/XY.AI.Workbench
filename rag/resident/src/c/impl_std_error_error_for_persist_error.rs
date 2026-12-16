use std::error::Error;
use crate::b::persist_error::PersistError;

impl Error for PersistError {}
