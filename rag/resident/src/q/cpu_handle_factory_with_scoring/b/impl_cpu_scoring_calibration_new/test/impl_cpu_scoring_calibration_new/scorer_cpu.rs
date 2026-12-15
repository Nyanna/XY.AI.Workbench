use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use std::fs;
use std::iter::Iterator;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

pub(crate) fn scorerCpu() -> (PathBuf, CpuScoringCalibration) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir()
        .join(format!("resident-score-{}-{now}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    let model = ModelDescriptor::e5_small_default(&path, DTypeD::F16);
    for file in model.weight_paths.iter().chain(std::iter::once(&model.config_path)) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, []).unwrap();
    }
    let cache = path.join("calibration");
    let registry = Arc::new(CpuKernelRegister::new());
    (path, CpuScoringCalibration::new(cache, Arc::new(model), registry).unwrap())
}
