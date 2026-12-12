use tree_sitter::Node;
use crate::diagnostic::Diagnostic;
use crate::rule::{Rule, SourceFile};
use crate::syntax::{children, is_comment, nodes, text};
pub(crate) struct TargetArch;
impl Rule for TargetArch {
    fn check_file(&self, file: &SourceFile<'_>, report: &mut Vec<Diagnostic>) {
        for node in nodes(file.root)
            .filter(|node| matches!(node.kind(), "attribute" | "macro_invocation"))
        {
            let parts = children(node);
            let name = match node.kind() {
                "attribute" => parts.iter().copied().find(|part| !is_comment(*part)),
                "macro_invocation" => node.child_by_field_name("macro"),
                _ => continue,
            };
            let Some(name) = name.map(|name| text(name, file.source)) else {
                continue;
            };
            let is_cfg = if node.kind() == "attribute" {
                matches!(name, "cfg" | "cfg_attr")
            } else {
                matches!(
                    name, "cfg" | "core::cfg" | "std::cfg" | "::core::cfg" | "::std::cfg"
                )
            };
            if !is_cfg {
                continue;
            }
            if let Some(args) = parts
                .into_iter()
                .find(|part| part.kind() == "token_tree")
            {
                let mut unsupported = Vec::new();
                check_cfg(name, args, file.source, &mut unsupported);
                for predicate in unsupported {
                    report
                        .push(
                            Diagnostic::at(
                                file.path,
                                predicate,
                                "target-arch",
                                "target_arch predicates must use x86_64; other targets are not supported",
                            ),
                        );
                }
            }
        }
    }
}
fn check_cfg<'tree>(
    name: &str,
    args: Node<'tree>,
    source: &str,
    unsupported: &mut Vec<Node<'tree>>,
) {
    let tokens = token_contents(args);
    let mut arguments = tokens.split(|node| node.kind() == ",");
    if let Some(condition) = arguments.next() {
        check_predicate(condition, source, unsupported);
    }
    if name == "cfg_attr" {
        for attribute in arguments {
            if let [name, args] = attribute {
                let name = text(*name, source);
                if matches!(name, "cfg" | "cfg_attr") && args.kind() == "token_tree" {
                    check_cfg(name, *args, source, unsupported);
                }
            }
        }
    }
}
fn check_predicate<'tree>(
    tokens: &[Node<'tree>],
    source: &str,
    unsupported: &mut Vec<Node<'tree>>,
) {
    let Some(key) = tokens.first().copied() else {
        return;
    };
    match text(key, source) {
        "target_arch" => {
            if !matches!(
                tokens, [_, equals, value] if equals.kind() == "=" && is_x86_64(text(*
                value, source))
            ) {
                unsupported.push(key);
            }
        }
        "all" | "any" | "not" => {
            if let [_, args] = tokens {
                if args.kind() == "token_tree" {
                    for predicate in token_contents(*args)
                        .split(|node| node.kind() == ",")
                    {
                        check_predicate(predicate, source, unsupported);
                    }
                }
            }
        }
        _ => {}
    }
}
fn token_contents(args: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = args.walk();
    args.children(&mut cursor)
        .skip(1)
        .take(args.child_count().saturating_sub(2))
        .filter(|node| !is_comment(*node))
        .collect()
}
fn is_x86_64(value: &str) -> bool {
    value == "\"x86_64\""
        || value
            .strip_prefix('r')
            .is_some_and(|raw| { raw.trim_matches('#') == "\"x86_64\"" })
}
