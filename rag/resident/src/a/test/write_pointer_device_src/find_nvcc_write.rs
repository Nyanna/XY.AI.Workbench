use std::convert::From;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn find_nvccWrite() -> Option<std::path::PathBuf> {
    let fixed = std::path::PathBuf::from("/usr/local/cuda-13.3/bin/nvcc");
    if fixed.exists() {
        return Some(fixed);
    }
    std::process::Command::new("nvcc")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|_| std::path::PathBuf::from("nvcc"))
}
