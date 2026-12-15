use crate::a::isa::Isa;
use std::is_x86_feature_detected;
use crate::a::isa::Isa::Scalar;

impl Isa {
    pub(crate) fn detect() -> Isa {
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
            {
                return Isa::Avx2Fma;
            }
        }
        Scalar
    }
}

#[cfg(test)]
#[path = "test/impl_isa_detect.rs"]
mod tests;
