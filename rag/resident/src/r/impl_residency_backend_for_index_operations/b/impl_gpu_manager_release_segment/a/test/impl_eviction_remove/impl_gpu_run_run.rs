use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_run::GpuRun;
use std::cmp::PartialEq;
use std::fs::read;
use std::fs::write;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::process::Command;
use std::string::ToString;
use std::vec::Vec;

impl GpuRun {
    pub(crate) fn run(&self, input: &[f32], normalize: bool, dtype: DTypeD) -> Option<Vec<u8>> {
        let dim = self.dim_of(input.len());
        let n = input.len() / dim;
        let in_path = self.dir.join("in.bin");
        let out_path = self.dir.join("out.bin");
        let raw: Vec<u8> = input.iter().flat_map(|x| x.to_le_bytes()).collect();
        write(&in_path, raw).unwrap();
        let code = match dtype {
            DTypeD::F32 => 0,
            DTypeD::F16 => 1,
            _ => 2,
        };
        let status = Command::new(&self.exe)
            .arg(&in_path)
            .arg(&out_path)
            .arg(n.to_string())
            .arg((normalize as u32).to_string())
            .arg(code.to_string())
            .status()
            .unwrap();
        if status.code() == Some(77) {
            return None;
        }
        assert!(status.success(), "harness failed: {status:?}");
        Some(read(&out_path).unwrap())
    }
}
