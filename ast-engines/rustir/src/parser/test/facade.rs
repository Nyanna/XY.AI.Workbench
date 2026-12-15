use super::*;
use crate::error::RustirResult;
use syn::parse_file;

fn facade(files: &[(&str, &str)]) -> RustirResult<Vec<RootExport>> {
    let sources = files.iter().map(|(path, text)| {
        (PathBuf::from(path), (text.to_string(), parse_file(text).unwrap()))
    }).collect();
    root_exports(Path::new("src/lib.rs"), &sources)
}

#[test]
fn direct_and_grouped_exports_keep_names_and_gates() {
    let exports = facade(&[
        ("src/lib.rs", "mod api; pub fn run() {} #[cfg(unix)] pub use crate::api::{Value as Alias, Other};"),
        ("src/api/mod.rs", "pub struct Value; pub struct Other; pub struct Hidden;"),
    ]).unwrap();
    assert_eq!(exports, [
        RootExport { name: "run".into(), target: "run".into(), gate: None },
        RootExport { name: "Alias".into(), target: "Value".into(), gate: Some("unix".into()) },
        RootExport { name: "Other".into(), target: "Other".into(), gate: Some("unix".into()) },
    ]);
}

#[test]
fn a_name_in_another_module_does_not_resolve_a_reexport() {
    let error = facade(&[("src/lib.rs", "mod api {} mod other { pub struct Value; } pub use api::Value;")]).unwrap_err();
    assert!(error.to_string().contains("api::Value"));
}

#[test]
fn public_module_paths_and_globs_are_rejected() {
    for text in ["pub mod api {}", "mod api {} pub use api::*;"] {
        assert!(facade(&[("src/lib.rs", text)]).is_err());
    }
}
