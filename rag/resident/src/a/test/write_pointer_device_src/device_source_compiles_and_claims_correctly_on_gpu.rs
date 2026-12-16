use crate::a::write_pointer_device_src::tests::harness_write::HARNESSWrite;
use crate::a::write_pointer_device_src::WRITE_POINTER_DEVICE_SRC;
use crate::a::write_pointer_device_src::tests::find_nvcc_write::find_nvccWrite;
use std::cmp::PartialEq;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::option::Option::Some;
use std::process::Command;
use std::string::String;

#[test]
fn device_source_compiles_and_claims_correctly_on_gpu() {
    let Some(nvcc) = find_nvccWrite() else {
        return;
    };
    let dir = temp_dir()
        .join(format!("xy_write_pointer_nvcc_{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    let src = dir.join("harness.cu");
    let exe = dir.join("harness");
    write(&src, format!("{WRITE_POINTER_DEVICE_SRC}\n{HARNESSWrite}")).unwrap();
    let build = Command::new(&nvcc)
        .arg("-arch=sm_75")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .output()
        .unwrap();
    assert!(
        build.status.success(), "nvcc failed: {}", String::from_utf8_lossy(& build
        .stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
    let _ = remove_dir_all(&dir);
    assert!(run.status.success(), "harness failed: {stdout}");
    let line = stdout.trim();
    assert!(line == "OK" || line == "SKIP", "unexpected harness output: {stdout}");
}
