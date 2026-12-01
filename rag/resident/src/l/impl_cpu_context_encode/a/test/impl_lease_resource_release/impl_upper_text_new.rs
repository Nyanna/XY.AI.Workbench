use crate::b::normalization_params::NormalizationParams;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::upper_text::UpperText;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl UpperText {
    pub(crate) fn new(steps: NormalizationParams) -> Arc<Self> {
        Arc::new(Self {
            steps,
            calls: AtomicUsize::new(0),
        })
    }
}
