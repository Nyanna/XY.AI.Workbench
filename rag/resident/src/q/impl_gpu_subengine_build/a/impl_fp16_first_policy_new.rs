use crate::a::d_type_d::DTypeD;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::resource_kind::ResourceKind;
use std::collections::HashMap;
use std::string::String;

impl Fp16FirstPolicy {
    pub(crate) fn new(default_dtype: DTypeD, kernel_names: HashMap<ResourceKind, String>) -> Self {
        Fp16FirstPolicy {
            default_dtype,
            kernel_names,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_fp16_first_policy_new.rs"]
mod tests;
