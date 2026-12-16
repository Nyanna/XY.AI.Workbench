use crate::c::advice_slot::AdviceSlot;
use crate::b::advice_target::AdviceTarget;
use crate::h::attached_index::AttachedIndex;
use crate::c::cpu_error::CpuError;
use crate::j::impl_cpu_manager_attach::a::cpu_index_spec::CpuIndexSpec;
use crate::i::cpu_manager::CpuManager;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::a::index_id::IndexId;
use crate::g::index_residency::IndexResidency;
use crate::e::index_slot::IndexSlot;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::a::lock::lock;
use crate::c::cpu_error::CpuError::AlreadyAttached;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl CpuManager {
    /// Builds the slot, the lazy index and the residency. Opens and loads nothing.
    pub(crate) fn attach(&self, spec: CpuIndexSpec) -> Result<(), CpuError> {
        let mut attached = lock(&self.attached);
        if attached.contains_key(&spec.index) {
            return Err(AlreadyAttached(spec.index));
        }
        let slot: IndexSlot = IndexSlot::default();
        let advice = Arc::new(AdviceSlot::default());
        let advisor: Arc<dyn AdviceTarget> = match spec.advisor {
            Some(explicit) => explicit,
            None => Arc::clone(&advice) as Arc<dyn AdviceTarget>,
        };
        let residency = Arc::new(
            IndexResidency::new(Arc::clone(&slot), Some(advisor), spec.idle_after),
        );
        let vector_bytes = spec.header.vector_bytes();
        let lazy = FileLazyIndex::new(spec.path, spec.header, spec.open, slot)
            .with_advice_slot(advice);
        attached
            .insert(
                spec.index,
                Arc::new(AttachedIndex {
                    lazy,
                    residency,
                    vector_bytes,
                }),
            );
        Ok(())
    }
}
