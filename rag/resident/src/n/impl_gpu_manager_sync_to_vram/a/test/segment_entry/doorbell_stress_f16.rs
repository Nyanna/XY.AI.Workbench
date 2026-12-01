use crate::a::d_type::DType;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stress::stress;

#[test]
    fn doorbell_stress_f16() {
        stress::<384>(DType::F16, 300);
    }
