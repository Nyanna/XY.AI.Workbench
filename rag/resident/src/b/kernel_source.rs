use crate::a::arch_level::ArchLevel;
use crate::a::d_type_d::DTypeD;
use std::clone::Clone;
use std::option::Option;

#[derive(Debug, Clone)]
pub(crate) struct KernelSource {
    pub(crate) name: &'static str,
    pub(crate) body: &'static str,
    pub(crate) entry: &'static str,
    pub(crate) dtypes: &'static [DTypeD],
    pub(crate) precompiled: Option<&'static [(ArchLevel, &'static [u8])]>,
}
