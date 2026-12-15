use crate::a::d_type::DTypeD;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::path::Path;
use std::sync::Arc;
use crate::a::device_kind::DeviceKind::CpuKind;

pub(crate) fn load_encoder() -> Arc<LoadedEncoder> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let desc = ModelDescriptor::e5_small_default(&dir, DTypeD::F32);
    Arc::new(
        ModelRegistry::with_builtin()
            .load_encoder(&desc, CpuKind)
            .expect("e5-small loads on the CPU"),
    )
}
