use crate::a::cpu_features::CpuFeatures;
use std::is_x86_feature_detected;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(crate) fn detect_cpu_featuresCapability() -> CpuFeatures {
    CpuFeatures {
        avx2: is_x86_feature_detected!("avx2"),
        f16c: is_x86_feature_detected!("f16c"),
        fma: is_x86_feature_detected!("fma"),
        vnni: is_x86_feature_detected!("avx512vnni") || is_x86_feature_detected!("avxvnni"),
    }
}
