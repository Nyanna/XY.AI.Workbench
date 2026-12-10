use crate::a::tree_filter::TreeFilter;
use std::default::Default;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl Default for TreeFilter {
    fn default() -> Self {
        Self {
            extensions: ownedImpl(EXTENSIONS),
            max_file_bytes: 1 << 20,
            skip_dirs: ownedImpl(SKIP_DIRS),
            follow_symlinks: false,
        }
    }
}

const EXTENSIONS: &[&str] = &[
    "txt", "md", "rst", "adoc", "rs", "toml", "py", "js", "jsx", "ts", "tsx", "java", "kt",
    "scala", "go", "c", "h", "cc", "cpp", "hpp", "cu", "cuh", "cs", "rb", "php", "swift", "sh",
    "bash", "sql", "json", "yaml", "yml", "xml", "html", "css", "ini", "cfg", "conf",
];

const SKIP_DIRS: &[&str] = &[".git", "target", ".bin", "node_modules"];

fn ownedImpl(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}
