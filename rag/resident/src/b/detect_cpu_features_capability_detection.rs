use crate::a::cpu_features::CpuFeatures;

#[cfg(not(target_arch = "x86_64"))]
fn detect_cpu_featuresCapabilityDetection() -> CpuFeatures {
    CpuFeatures::default()
}
