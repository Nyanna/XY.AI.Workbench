use std::path::Path;
use tempfile::tempdir;
use crate::{check_file_candidate, Diagnostic};
use std::fs::{create_dir_all, write};
fn findings(source: &str, directory: &Path) -> Vec<Diagnostic> {
    let source_root = directory.join("src");
    create_dir_all(&source_root).unwrap();
    write(directory.join("rust-check.toml"), "").unwrap();
    check_file_candidate(&source_root.join("lib.rs"), source)
        .unwrap()
        .into_iter()
        .filter(|finding| {
            finding.rule == "qualified-path" || finding.rule == "rust-syntax"
        })
        .collect()
}
#[test]
fn rejects_importable_paths_in_types_expressions_and_patterns() {
    let project = tempdir().unwrap();
    let source = r#"use crate::queues::QueueKind;
use crate::other::{self, Item};
fn run(kind: QueueKind) -> std::io::Result<()> {
    match kind {
        QueueKind::Cpu => crate::queues::run(),
        QueueKind::Gpu(id) => other::run(id),
        QueueKind::Shared { id } => other::run(id),
    }
    let _ = ::std::path::Path::new(".");
    let _ = std::mem::size_of::<other::Item>();
    let _ = std::format!("QueueKind::Cpu");
    Ok(())
}"#;
    let findings = findings(source, project.path());
    let paths = [
        (3, "std::io::Result"),
        (5, "QueueKind::Cpu"),
        (5, "crate::queues::run"),
        (6, "QueueKind::Gpu"),
        (6, "other::run"),
        (7, "QueueKind::Shared"),
        (7, "other::run"),
        (9, "::std::path::Path"),
        (10, "other::Item"),
        (10, "std::mem::size_of"),
        (11, "std::format"),
    ];
    assert_eq!(findings.len(), paths.len(), "{findings:#?}");
    for (diagnostic, (line, path)) in findings.iter().zip(paths) {
        assert_eq!(diagnostic.rule, "qualified-path");
        assert_eq!(diagnostic.line, line);
        assert!(diagnostic.message.contains(& format!("`{path}`")), "{diagnostic:?}");
    }
}
#[test]
fn allows_associated_items_and_paths_outside_the_file_import_scope() {
    let project = tempdir().unwrap();
    let source = r#"use crate::queues::QueueKind::Cpu;
use std::path::Path;
#[allow(clippy::needless_return)]
fn run<T: Trait>() -> T::Output {
    let _ = Cpu;
    let _ = Path::new(".");
    let _ = u8::MAX;
    let _ = T::DefaultValue;
    let _ = <T as Trait>::VALUE;
    mod local { pub fn run() {} }
    local::run();
    opaque!(crate::hidden::run());
    let _ = "QueueKind::Cpu";
    // QueueKind::Cpu
    todo!()
}
mod nested { pub(in crate::nested) fn run() { std::mem::drop(()); } }
struct Wrapper;
impl Wrapper { fn new() -> Self { Self::build() } }
"#;
    let findings = findings(source, project.path());
    assert!(findings.is_empty(), "{findings:#?}");
}
#[test]
fn distinguishes_local_enum_variants_from_associated_constants() {
    let project = tempdir().unwrap();
    let source = r#"enum QueueKind { CPU }
impl QueueKind { const DefaultKind: Self = Self::CPU; }
fn run() {
    let _ = QueueKind::CPU;
    let _ = QueueKind::DefaultKind;
}
"#;
    let findings = findings(source, project.path());
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].rule, "qualified-path");
    assert_eq!(findings[0].line, 4);
}
#[test]
fn shortens_associated_functions_to_their_importable_type() {
    let project = tempdir().unwrap();
    let source = r#"use half::{bf16, f16 as Half};
fn run() {
    let _ = half::f16::from_f32(0.0);
    let _ = ::half::bf16::from_f32(0.0);
    let _ = bf16::from_f32(0.0);
    let _ = Half::from_f32(0.0);
    let _ = core::primitive::f32::from_bits(0);
    crate::f16::convert();
}
"#;
    let findings = findings(source, project.path());
    let paths = [
        "half::f16",
        "::half::bf16",
        "core::primitive::f32",
        "crate::f16::convert",
    ];
    assert_eq!(findings.len(), paths.len(), "{findings:#?}");
    for (diagnostic, path) in findings.iter().zip(paths) {
        assert!(diagnostic.message.contains(& format!("`{path}`")), "{diagnostic:?}");
    }
}
#[test]
fn shortens_ambiguous_members_to_their_importable_type() {
    let project = tempdir().unwrap();
    let source = r#"use crate::numeric::{self, DType, Limits};
enum Local { F32 }
fn run() {
    let _ = crate::numeric::DType::F32;
    let _ = DType::F32;
    let _ = crate::numeric::Limits::MAX;
    let _ = Limits::MAX;
    let _ = numeric::MAX;
    let _ = Local::F32;
}
"#;
    let findings = findings(source, project.path());
    let paths = [
        "crate::numeric::DType",
        "crate::numeric::Limits",
        "numeric::MAX",
        "Local::F32",
    ];
    assert_eq!(findings.len(), paths.len(), "{findings:#?}");
    for (diagnostic, path) in findings.iter().zip(paths) {
        assert!(diagnostic.message.contains(& format!("`{path}`")), "{diagnostic:?}");
    }
}
#[test]
fn keeps_enum_qualification_when_variant_imports_would_conflict() {
    let project = tempdir().unwrap();
    let source = r#"use crate::device::{DeviceHandle as Handle, DeviceKind};
use crate::device::DeviceClass::Gpu;
fn run() {
    let _ = Handle::Cpu;
    let _ = crate::device::DeviceHandle::Cpu;
    let _ = DeviceKind::Cpu;
    let _ = Handle::Gpu(0);
    let _ = Handle::Local;
    let _ = crate::device::DeviceHandle::Local;
}
"#;
    let findings = findings(source, project.path());
    assert_eq!(findings.len(), 3, "{findings:#?}");
    assert_eq!(findings[0].line, 5);
    assert_eq!(
        findings[0].message,
        "use `Handle::Cpu` instead of `crate::device::DeviceHandle::Cpu`"
    );
    assert_eq!(findings[1].line, 8);
    assert!(findings[1].message.starts_with("import `Handle::Local`"));
    assert_eq!(findings[2].line, 9);
    assert!(
        findings[2].message.starts_with("import `crate::device::DeviceHandle::Local`")
    );
}
#[test]
fn shortens_conflicting_variants_with_the_smallest_available_binding() {
    let project = tempdir().unwrap();
    let source = r#"use crate::device::DeviceClass::Cpu as ClassCpu;
enum Local { Cpu }
fn run() {
    let _ = self::Local::Cpu;
    let _ = crate::device::DeviceHandle::Cpu;
    let _ = crate::device::DeviceClass::Cpu;
}
"#;
    let findings = findings(source, project.path());
    let messages: Vec<_> = findings
        .iter()
        .map(|finding| finding.message.as_str())
        .collect();
    assert_eq!(
        messages, ["use `Local::Cpu` instead of `self::Local::Cpu`",
        "import `crate::device::DeviceHandle` in the file header and use `DeviceHandle::Cpu`",
        "use `ClassCpu` instead of `crate::device::DeviceClass::Cpu`",]
    );
}
#[test]
fn keeps_longer_enum_paths_if_importing_the_enum_would_also_conflict() {
    let project = tempdir().unwrap();
    let source = r#"use crate::device::main::Kind;
fn run() {
    let _ = Kind::Cpu;
    let _ = crate::device::other::Kind::Cpu;
}
"#;
    let findings = findings(source, project.path());
    assert!(findings.is_empty(), "{findings:#?}");
}
#[test]
fn allows_opt_out_by_rule_name() {
    let project = tempdir().unwrap();
    let source = "fn run() { std::mem::drop(()); }";
    assert_eq!(findings(source, project.path()).len(), 1);
    write(
            project.path().join("rust-check.toml"),
            "disabled_rules = ['qualified-path']\n",
        )
        .unwrap();
    let candidate = project.path().join("src/lib.rs");
    assert!(check_file_candidate(& candidate, source).unwrap().is_empty());
}
