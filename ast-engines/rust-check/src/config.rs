use std::fs;
use std::path::{Path, PathBuf};
use regex::Regex;
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    pub source_roots: Vec<PathBuf>,
    pub test_directories: Vec<String>,
    pub cfg_test_directory: Option<String>,
    pub forbidden_file_stems: Vec<String>,
    pub declarations_only_in_non_leaf: bool,
    pub no_compile_time_assertions: bool,
    pub no_alias_chains: bool,
    #[serde(deserialize_with = "optional_regex")]
    pub forbidden_import_root: Option<Regex>,
    #[serde(deserialize_with = "optional_regex")]
    pub forbidden_import_segment: Option<Regex>,
    pub forbidden_public_types: Vec<String>,
    pub forbid_public_raw_pointers: bool,
    pub public_api_exceptions: Vec<PathBuf>,
    pub layers: Option<Layers>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            source_roots: vec![PathBuf::from("src")],
            test_directories: vec!["test".into(), "tests".into()],
            cfg_test_directory: None,
            forbidden_file_stems: Vec::new(),
            declarations_only_in_non_leaf: false,
            no_compile_time_assertions: false,
            no_alias_chains: false,
            forbidden_import_root: None,
            forbidden_import_segment: None,
            forbidden_public_types: Vec::new(),
            forbid_public_raw_pointers: false,
            public_api_exceptions: Vec::new(),
            layers: None,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layers {
    pub ordered: Vec<String>,
    #[serde(default)]
    pub contiguous_directories: bool,
    pub entry_file: Option<PathBuf>,
}
impl Layers {
    pub(crate) fn present_directories(&self, root: &Path) -> Vec<&str> {
        self.ordered
            .iter()
            .filter(|name| root.join(name).is_dir())
            .map(String::as_str)
            .collect()
    }
}
fn optional_regex<'de, D>(deserializer: D) -> Result<Option<Regex>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)?
        .map(|pattern| Regex::new(&pattern).map_err(serde::de::Error::custom))
        .transpose()
}
impl Config {
    pub fn load(project: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let path = project.join("rust-check.toml");
        match fs::read_to_string(&path) {
            Ok(text) => {
                toml::from_str(&text)
                    .map_err(|error| format!("{}: {error}", path.display()).into())
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(Self::default())
            }
            Err(error) => Err(format!("{}: {error}", path.display()).into()),
        }
    }
    pub fn is_test_path(&self, path: &Path) -> bool {
        self.test_directories.iter().any(|name| below_directory(path, name))
    }
}
pub(crate) fn below_directory(path: &Path, name: &str) -> bool {
    path.parent().is_some_and(|parent| parent.iter().any(|part| part == name))
}
