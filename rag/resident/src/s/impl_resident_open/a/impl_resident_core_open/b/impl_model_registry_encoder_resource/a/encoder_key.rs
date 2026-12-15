use crate::a::resource_key::ResourceKey;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn encoder_key(architecture: &str, class: DeviceClass) -> ResourceKey {
    let class = match class {
        CpuKind => "cpu",
        GpuKind => "gpu",
    };
    format!("{architecture}:{class}")
}

#[cfg(test)]
#[path = "test/encoder_key.rs"]
mod tests;
