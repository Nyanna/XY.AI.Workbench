use crate::a::d_type::DType;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::scenario::scenario;

#[test]
    fn real_launch_odd_dim_f16() {
        scenario::<37>(DType::F16);
    }
