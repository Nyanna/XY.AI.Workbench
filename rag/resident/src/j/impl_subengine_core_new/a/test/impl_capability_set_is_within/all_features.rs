use crate::a::cpu_features::CpuFeatures;

pub(crate) fn all_features() -> CpuFeatures {
    CpuFeatures {
        avx2: true,
        f16c: true,
        fma: true,
        vnni: true,
    }
}
