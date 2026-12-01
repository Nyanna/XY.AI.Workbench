use crate::a::d_type::DType;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stress::stress;

#[test]
    fn doorbell_stress_f32() {
        stress::<384>(DType::F32, 300);
    }
