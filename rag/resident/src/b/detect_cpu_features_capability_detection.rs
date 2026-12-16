use crate::a::cpu_features::CpuFeatures;

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn detect_cpu_featuresCapabilityDetection() -> CpuFeatures {
    CpuFeatures::default()
}
