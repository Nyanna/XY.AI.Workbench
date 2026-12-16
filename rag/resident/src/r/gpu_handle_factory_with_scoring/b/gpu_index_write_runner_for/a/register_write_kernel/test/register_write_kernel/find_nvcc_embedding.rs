use std::env::var;
use std::process::Command;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option;
use std::string::String;
use std::string::ToString;

pub(crate) fn find_nvccEmbedding() -> Option<String> {
    let candidates = [
        var("CUDA_HOME").map(|h| format!("{h}/bin/nvcc")).unwrap_or_default(),
        "/usr/local/cuda-13.3/bin/nvcc".to_string(),
        "nvcc".to_string(),
    ];
    candidates
        .into_iter()
        .filter(|c| !c.is_empty())
        .find(|c| {
            Command::new(c)
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
}
