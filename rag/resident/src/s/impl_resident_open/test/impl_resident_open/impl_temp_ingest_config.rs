use crate::a::device_selection::DeviceSelection;
use crate::b::resident_config::ResidentConfig;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use std::borrow::ToOwned;
use std::option::Option::Some;
use std::path::Path;
use crate::a::device_selection::DeviceSelection::CpuOnly;

impl TempIngest {
    pub(crate) fn config(&self) -> ResidentConfig {
        let model = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("model/multilingual-e5-small");
        let mut cfg = ResidentConfig::new(model, self.0.join("index"));
        cfg.devices = CpuOnly;
        cfg.workers = Some(2);
        cfg.indexes.push("docs".to_owned());
        cfg
    }
}
