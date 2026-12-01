use crate::a::cpu_features::CpuFeatures;
use crate::c::impl_fingerprint_detect::a::cpu_features_text::cpu_features_text;
use std::default::Default;

#[test]
fn cpu_features_text_uses_fixed_order() {
    let f = CpuFeatures {
        avx2: true,
        f16c: false,
        fma: true,
        vnni: true,
    };
    assert_eq!(cpu_features_text(f), "avx2,fma,vnni");
    assert_eq!(cpu_features_text(CpuFeatures::default()), "");
}
