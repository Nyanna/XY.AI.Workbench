use std::error::Error;
use crate::b::result_error_chain::ResultErrorChain;

impl Error for ResultErrorChain {}
