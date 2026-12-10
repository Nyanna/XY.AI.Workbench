use crate::b::normalization_params::NormalizationParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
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
