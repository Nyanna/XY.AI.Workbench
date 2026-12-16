use crate::b::result_error_chain::ResultErrorChain;
use std::error::Error;

impl Error for ResultErrorChain {}
