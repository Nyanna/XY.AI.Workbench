use crate::a::arch_level::ArchLevel;
use crate::a::d_type::DTypeD;
use crate::b::kernel_key::KernelKey;
use crate::a::variant::Variant;
use std::default::Default;
use std::string::ToString;
use crate::a::arch_level::ArchLevel::Sm75;

pub(crate) fn keyKernel(name: &str) -> KernelKey {
    KernelKey {
        name: name.to_string(),
        dtype: DTypeD::F32,
        arch: Sm75,
        variant: Variant::default(),
    }
}
