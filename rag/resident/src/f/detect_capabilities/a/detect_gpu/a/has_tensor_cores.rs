use crate::a::compute_capability::ComputeCapability;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn has_tensor_cores(cc: ComputeCapability, device_name: Option<&str>) -> bool {
    if cc.major < 7 {
        return false;
    }
    match device_name {
        None => true,
        Some(name) => {
            let upper = name.to_ascii_uppercase();
            !TENSOR_CORE_EXCLUSIONS.iter().any(|p| upper.contains(p))
        }
    }
}

pub(crate) const TENSOR_CORE_EXCLUSIONS: [&str; 4] = ["TU116", "TU117", "GTX 16", "GTX16"];

#[cfg(test)]
#[path = "test/has_tensor_cores.rs"]
mod tests;
