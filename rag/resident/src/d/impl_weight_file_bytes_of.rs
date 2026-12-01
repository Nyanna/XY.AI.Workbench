use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use std::ops::Index;

impl WeightFile {
    pub(crate) fn bytes_of(&self, info: &WeightInfo) -> &[u8] {
        let b = self.data_start + info.data_begin as usize;
        let e = self.data_start + info.data_end as usize;
        &self.mmap[b..e]
    }
}
