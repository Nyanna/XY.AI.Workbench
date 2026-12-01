use crate::e::cpu_measurer::CpuMeasurer;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl CpuMeasurer {
    pub(crate) fn warm_up(&self, key: &(String, usize)) -> Result<(), String> {
        if lock(&self.warmed).contains(key) {
            return Ok(());
        }
        self.scan(key.1)?;
        lock(&self.warmed).insert(key.clone());
        Ok(())
    }
}
