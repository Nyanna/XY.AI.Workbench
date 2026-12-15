use crate::a::d_type_d::DTypeD;
use crate::a::resource_key::ResourceKey;

/// Lifecycle key of a kernel of the given name and element type.
pub(crate) fn kernel_resource_key(name: &str, dtype: DTypeD) -> ResourceKey {
    format!("kernel:{name}:{dtype:?}")
}

#[cfg(test)]
#[path = "test/kernel_resource_key.rs"]
mod tests;
