use crate::a::d_type::DType;
use crate::a::resource_key_type::ResourceKey;

/// Lifecycle key of a kernel of the given name and element type.
pub(crate) fn kernel_resource_key(name: &str, dtype: DType) -> ResourceKey {
    format!("kernel:{name}:{dtype:?}")
}

#[cfg(test)]
#[path = "test/kernel_resource_key.rs"]
mod tests;
