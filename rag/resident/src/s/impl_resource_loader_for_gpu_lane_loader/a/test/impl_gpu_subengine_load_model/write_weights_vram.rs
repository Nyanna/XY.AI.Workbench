use std::fs::write;
use std::convert::From;
use std::iter::Iterator;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

/// Writes a safetensors file; tensor `i` holds `count` f32 values of `i + 1`.
pub(crate) fn write_weightsVram(path: &Path, tensors: &[(&str, usize)]) {
    let mut header = String::from("{");
    let mut data: Vec<u8> = Vec::new();
    for (i, (name, count)) in tensors.iter().enumerate() {
        let begin = data.len();
        for _ in 0..*count {
            data.extend_from_slice(&((i + 1) as f32).to_le_bytes());
        }
        if i > 0 {
            header.push(',');
        }
        header
            .push_str(
                &format!(
                    "\"{name}\":{{\"dtype\":\"F32\",\"shape\":[{count}],\"data_offsets\":[{begin},{}]}}",
                    data.len()
                ),
            );
    }
    header.push('}');
    while header.len() % 8 != 0 {
        header.push(' ');
    }
    let mut file = Vec::new();
    file.extend_from_slice(&(header.len() as u64).to_le_bytes());
    file.extend_from_slice(header.as_bytes());
    file.extend_from_slice(&data);
    write(path, file).unwrap();
}
