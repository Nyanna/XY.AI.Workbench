use super::*;
use crate::parser::dependencies::item_names;
use syn::parse_file;
#[test]
fn keeps_only_used_local_variants_and_resolves_enum_aliases() {
    let file = parse_file(
            concat!(
                "mod kinds { enum Choice { First, Second, Third } }\n",
                "use crate::kinds::Choice as Pick;\n",
                "use Pick::{First as One, Second};\n", "use external::Choice::Third;\n",
                "fn select(p: Pick) { match p { One => (), _ => {} };\n",
                "    let _ = Pick::Second; let _ = Third; }",
            ),
        )
        .unwrap();
    let mut variants = Variants::default();
    variants.record(&file.items);
    let dependencies = variants
        .imports(&file.items)
        .dependencies(item_names(file.items.last().unwrap()));
    assert!(dependencies.contains("Choice"));
    assert!(dependencies.contains("crate::Choice::First as One"));
    assert!(! dependencies.contains("crate::Choice::Second"));
    assert!(! dependencies.contains("crate::Choice::Third"));
}
