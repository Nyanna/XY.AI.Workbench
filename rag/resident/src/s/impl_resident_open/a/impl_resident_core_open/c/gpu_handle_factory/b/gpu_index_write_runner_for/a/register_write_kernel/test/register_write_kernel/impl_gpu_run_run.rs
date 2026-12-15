use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;
use std::vec::Vec;
use std::fs::read;
use std::fs::write;
use std::process::Command;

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
