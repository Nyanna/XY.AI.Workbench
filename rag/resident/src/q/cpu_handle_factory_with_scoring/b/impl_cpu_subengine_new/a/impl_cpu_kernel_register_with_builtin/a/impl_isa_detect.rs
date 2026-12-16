#[cfg(target_arch = "x86_64")]
use crate::a::isa::Isa::Avx2Fma;
use crate::a::isa::Isa::Scalar;
use crate::a::isa::Isa;
use std::is_x86_feature_detected;

impl Isa {
    pub(crate) fn detect() -> Isa {
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2")
                && is_x86_feature_detected!("fma")
            {
                return Avx2Fma;
            }
        }
        Scalar
    }
}

#[cfg(test)]
#[path = "test/impl_isa_detect.rs"]
mod tests;
