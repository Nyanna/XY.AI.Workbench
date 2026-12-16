use crate::a::d_type_d::DTypeD;
use crate::b::kernel_key::KernelKey;
use crate::a::variant::Variant;
use crate::a::arch_level::ArchLevel::Sm75;
use std::default::Default;
use std::string::ToString;

pub(crate) fn keyKernel(name: &str) -> KernelKey {
    KernelKey {
        name: name.to_string(),
        dtype: DTypeD::F32,
        arch: Sm75,
        variant: Variant::default(),
    }
}
