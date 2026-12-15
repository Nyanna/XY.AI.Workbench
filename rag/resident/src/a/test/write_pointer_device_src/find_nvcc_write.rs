use std::convert::From;
use std::option::Option::Some;
use std::option::Option;
use std::path::PathBuf;
use std::process::Command;

pub(crate) fn find_nvccWrite() -> Option<PathBuf> {
    let fixed = PathBuf::from("/usr/local/cuda-13.3/bin/nvcc");
    if fixed.exists() {
        return Some(fixed);
    }
    Command::new("nvcc")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|_| PathBuf::from("nvcc"))
}
