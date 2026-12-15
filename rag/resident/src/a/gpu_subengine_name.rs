use std::string::String;

/// Name of the GPU sub-engine of `ordinal`; the engine builder registers its handle under it.
pub(crate) fn gpu_subengine_name(ordinal: u32) -> String {
    format!("gpu:{ordinal}")
}
