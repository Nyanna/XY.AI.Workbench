use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use std::ops::Index;
use std::option::Option;

impl WeightFile {
    pub(crate) fn info(&self, name: &str) -> Option<&WeightInfo> {
        self.index.get(name).map(|&i| &self.infos[i])
    }
}
