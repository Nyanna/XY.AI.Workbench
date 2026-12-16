use crate::a::resource_key::ResourceKey;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::Cpu;
use crate::a::device_kind::DeviceKind::Gpu;

pub(crate) fn encoder_key(architecture: &str, class: DeviceClass) -> ResourceKey {
    let class = match class {
        Cpu => "cpu",
        Gpu => "gpu",
    };
    format!("{architecture}:{class}")
}

#[cfg(test)]
#[path = "test/encoder_key.rs"]
mod tests;
