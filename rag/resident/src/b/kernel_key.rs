use crate::a::arch_level::ArchLevel;
use crate::a::d_type_d::DTypeD;
use crate::a::variant::Variant;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct KernelKey {
    pub(crate) name: String,
    pub(crate) dtype: DTypeD,
    pub(crate) arch: ArchLevel,
    pub(crate) variant: Variant,
}
