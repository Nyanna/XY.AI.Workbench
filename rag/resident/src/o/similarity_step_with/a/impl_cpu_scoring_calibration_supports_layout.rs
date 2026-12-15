use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use std::cmp::PartialEq;

impl CpuScoringCalibration {
    pub(crate) fn supports_layout(&self, dimension: usize, dtype: DTypeD) -> bool {
        self.model.dimension == dimension && self.model.storage_dtype == dtype
    }
}
