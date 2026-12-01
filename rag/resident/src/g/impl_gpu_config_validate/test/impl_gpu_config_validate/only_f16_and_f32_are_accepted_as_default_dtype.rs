use crate::a::d_type::DType;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::invalid_config::invalidConfig;
use std::default::Default;

#[test]
fn only_f16_and_f32_are_accepted_as_default_dtype() {
    let mut cfg = GpuConfig::default();
    cfg.default_dtype = DType::F32;
    assert!(cfg.validate().is_ok());
    for dtype in [DType::BF16, DType::U8, DType::U32, DType::I64] {
        cfg.default_dtype = dtype;
        assert!(invalidConfig(&cfg).contains("dtype"), "{dtype:?}");
    }
}
