use crate::b::result_error_chain::ResultErrorChain;

impl ResultErrorChain {
    /// All result errors are planning configuration errors; retrying is not meaningful.
    pub(crate) fn is_configuration_error(&self) -> bool {
        true
    }
}

#[cfg(test)]
#[path = "test/impl_result_error_chain_is_configuration_error.rs"]
mod tests;
