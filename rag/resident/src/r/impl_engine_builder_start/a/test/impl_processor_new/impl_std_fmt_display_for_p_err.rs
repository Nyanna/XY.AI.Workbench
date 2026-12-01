#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_processor_new::tests::p_err::PErr;

impl std::fmt::Display for PErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "perr")
    }
}
