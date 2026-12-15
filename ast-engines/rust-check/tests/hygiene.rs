use std::fs::{read_dir, read_to_string};
use tree_sitter_rust::LANGUAGE;
use std::path::Path;
use rust_check::check_project;
use tree_sitter::{Node, Parser};
#[test]
fn project_passes_its_own_architecture_rules() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    let findings = check_project(project).unwrap();
    assert!(findings.is_empty(), "{findings:#?}");
}
#[test]
fn source_and_tests_use_direct_imports() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut parser = Parser::new();
    parser.set_language(&LANGUAGE.into()).unwrap();
    for directory in ["src", "tests"] {
        assert_direct_imports(&project.join(directory), &mut parser);
    }
}
fn assert_direct_imports(path: &Path, parser: &mut Parser) {
    if path.is_dir() {
        for entry in read_dir(path).unwrap() {
            assert_direct_imports(&entry.unwrap().path(), parser);
        }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
        let source = read_to_string(path).unwrap();
        let tree = parser.parse(&source, None).unwrap();
        assert!(! tree.root_node().has_error(), "{}", path.display());
        assert!(
            ! contains_import_alias(tree.root_node()), "{} uses an import alias", path
            .display()
        );
    }
}
fn contains_import_alias(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    node.kind() == "use_as_clause"
        || node.named_children(&mut cursor).any(contains_import_alias)
}
