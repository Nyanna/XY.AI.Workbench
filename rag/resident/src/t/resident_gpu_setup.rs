use crate::a::model_id::ModelId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::t::device_counters::DeviceCounters;
use crate::t::gpu_setup::GpuSetup;
use crate::t::index_store::IndexStore;
use crate::t::resident_gpu_config::resident_gpu_config;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::clone::Clone;
use std::env;
use std::process;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::vec::Vec;

static NEXT_WORK_DIR: AtomicU64 = AtomicU64::new(0);

/// GPU sub-engine setup of device `ordinal` with 128 MiB of VRAM index segments (about 170k
/// half-precision rows of the e5-small dimension) and 32 MiB of workspace.
pub(crate) fn resident_gpu_setup(
    ordinal: u32,
    descriptor: &ModelDescriptor,
    indexes: Vec<Arc<IndexStore>>,
    plans: WritePlanRegistry,
    counters: Arc<DeviceCounters>,
) -> GpuSetup {
    let work_dir = env::temp_dir().join(format!(
        "xy-resident-nvcc-{}-{ordinal}-{}",
        process::id(),
        NEXT_WORK_DIR.fetch_add(1, Ordering::Relaxed)
    ));
    GpuSetup {
        ordinal,
        gpu: resident_gpu_config(128 << 20, 32 << 20),
        work_dir,
        token_budget: 4096,
        model: ModelId(descriptor.model_id.clone()),
        descriptor: Arc::new(descriptor.clone()),
        encoder_dtypes: Vec::new(),
        segment_rows: 4096,
        indexes,
        plans,
        counters,
        profiles: Vec::new(),
    }
}
